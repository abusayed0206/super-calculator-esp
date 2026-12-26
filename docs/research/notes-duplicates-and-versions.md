# Duplicates, near duplicates and OS versions

How to read this file

- **Measured**: computed on 2026-12-26 from the ROM files on this PC. All 340 hashes in images.csv matched the files.
- **Documented**: stated by the linked page or by the project's own notes. Items marked "search summary" were seen only in a WebSearch result, not on the page itself.
- **Inference**: my conclusion. These sit under Inferences or are marked in the text.
- **Shared content** means the share of distinct 8-byte sequences of the smaller image that also occur in the other one. It ignores shifts, which plain byte comparison does not. For images over 2 MB it uses a 1 in 16 sample. It is a similarity hint, not a functional comparison.
- MB means 1,000,000 bytes. Faces are extra (all faces together are about 35 MB).
- Web pages were read in Chrome in a separate tab. WebSearch was used to find pages, and where noted as the only source. No ROM was downloaded or sent anywhere.

## Which images are identical or nearly identical, and what would dropping them save?

### Takeaway
The 340 images hold only 294 different files. Removing repeated bytes alone saves 170.6 of 980.8 MB and loses no firmware. A grouping into 70 families keeps 75 cards (109.5 MB), offers 37 optional ones (46.6 MB) and drops 228 (824.8 MB, 84%).

### Cited Findings

**Totals**

| Set | Cards | Names covered | MB |
|---|---:|---:|---:|
| Everything today | 340 | 180 | 980.8 |
| Same cards, each distinct file stored once | 340 (294 files) | 180 | 810.3 |
| Keep only | 75 | 73 | 109.5 |
| Keep + optional | 112 | 105 | 156.0 |
| Drop | 228 | 75 names disappear, each represented by a relative | 824.8 |

- Six graphing families hold 701.4 MB of the 824.8 MB drop: CG50 226.6, ClassPad II 138.8, CG10/20 107.3, CG100 95.4, GII 67.5 and GIII 65.7. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)
- All scientific and vintage cards together take little space. Dropping those is about a shorter list, not about size. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

**Byte-identical groups (34 groups, SHA-256)** — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

| Size each | Identical images |
|---|---|
| 256 KB | fx-991EX desktop = fx-570EX |
| 256 KB | fx-82EX desktop = fx-85EX = fx-350EX |
| 256 KB | fx-82CN X = fx-350CN X |
| 256 KB | fx-82LA X = fx-350LA X |
| 256 KB | fx-82DE X = fx-85DE X |
| 256 KB | fx-570AR X = fx-991AR X |
| 256 KB | fx-85CE X = fx-350CE X |
| 256 KB | fx-82SP X = 82SP X II = 85SP X II = 350SP X = 350SP X II |
| 256 KB | fx-570SP X = 570SP X II = 991SP X = 991SP X II |
| 128 KB | fx-82LA PLUS = fx-350LA PLUS; fx-570LA PLUS = fx-991LA PLUS |
| 128 KB | fx-82 = 85 = 350ES PLUS (2nd edition); fx-570 = 991ES PLUS (2nd edition) |
| 128 KB | fx-115ES PLUS = fx-991ES PLUS C (2nd edition) |
| 128 KB | fx-570ES = fx-82ES |
| 128 KB | Black = white fx-82ES PLUS trial, once for disc 330 and once for disc 3.0d |
| 11.9 MB | fx-CG100 = GRAPH MATH+ = fx-1AU GRAPH, at 2.00, 2.10 and 2.20 |
| 11.9 MB | fx-CG50 = GRAPH 90+E, at 3.20, 3.30, 3.40, 3.50, 3.60, 3.70 and 3.80 |
| 3.9 MB | fx-9860GIII (3.71, board 835A) = fx-9750GIII = GRAPH 35+E II |
| 512 KB | HP 48G = 48G+ = 48GX (ROM R) |
| 256 KB | HP 48S = 48SX (ROM E); HP 48S = 48SX (ROM J) |
| 1 MB | HP 39G = HP 40G |
| 24 KB | HP-41C = HP-41CV |
| 18 KB | TI-58 = TI-59 |

- The fx-570ES and fx-82ES share one image and differ only in face and labels. — [local PLUS notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/plus/README.md)

**Nearly identical (same size, bytes in place)** — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

| Pair | Differing bytes | Meaning |
|---|---:|---|
| HP-45 / HP-45 early | 1 | A real bug fix, see the HP section |
| TI-85 5.0 / 6.0 | 4 | |
| HP 48SX C / D | 5 | |
| fx-9860GII family, same OS and CPU | 7 to 9 | Board ID and checksum |
| TI-83 Plus 1.17 / 1.18 | 9 | |
| HP 48SX B / C | 74 | |
| HP 48GX K / L | 658 (0.13%) | |
| HP 48SX D / E | 2,694 (1.0%) | |
| TI-84 Plus 2.21 / 2.22 | 3,046 (0.29%) | |
| TI-73 1.50 / 1.60 | 3.1% | |
| TI-85 4.0 / 5.0 | 3.4% | |
| HP-35 / HP-35 early | 4.4% | A real bug fix |

- Byte difference misleads for shifted code. Boards 810A and 810F of fx-CG50 3.80 differ in 44% of bytes in place but share 96% of their content. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)
- TI-83 Plus and TI-83 Plus SE (both 1.19) share about 100% of content, as do TI-84 Plus and TI-84 Plus SE (both 2.55MP). — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)
- Two pairs that look like duplicates are not: the three TI-30X MathPrint models share only 31 to 38%, and HP-38E and HP-38C only 14%. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

**All 70 families**

The number in brackets is the image count. "Keep" plus "optional" plus "drop" lists every one of the 340 images once (checked by script). Ids ending in `@name` are cards that share one file. Where "keep" is "none", the optional card is the representative.

| Family | Keep | Optional | Drop | What differs | Images dropped | MB saved |
|---|---|---|---|---|---:|---:|
| ClassWiz EX advanced (international) (3) | `fx-991ex` | - | `fx-570ex`, `fx-991ex-hardware` | 570EX is byte-identical (570 = battery, 991 = solar + battery). The "hardware" card is the retail ROM (CY-235F), not the desktop build (CY-234F); same model. | 2 | 0.5 |
| ClassWiz EX basic (international, UK) (6) | `fx-82ex` | `fx-85gtx` | `fx-85ex`, `fx-350ex`, `fx-82ex-cy230e`, `fx-83gtx` | 85EX and 350EX byte-identical to 82EX. Basic tier: 274 functions against 552 for 991EX. 83/85GT X are the UK names (CY-213A/214A). | 4 | 1.0 |
| ClassWiz LA X (Latin America) (4) | none | `fx-570lax` | `fx-991lax`, `fx-82lax`, `fx-350lax` | 991/570: same tag CY-273F, 98% shared content, Spanish menus. 82/350 byte-identical basic tier. 570LA X is taken from an official emulator package, 991LA X from a third-party project. | 3 | 0.8 |
| ClassWiz CN X (China) (5) | `fx-991cnx-f` | `fx-82cnx` | `fx-991cnx`, `fx-991cnx-c`, `fx-350cnx` | Chinese menus; no spreadsheet, no QR. 991: three builds of one model (desktop C, hardware C, hardware F). 350 byte-identical to 82. | 3 | 0.8 |
| ClassWiz VN X (Vietnam) (2) | `fx-580vnx` | - | `fx-580vnx-desktop` | Vietnamese interface; no spreadsheet, no QR. Two builds of CY-298A. | 1 | 0.3 |
| ClassWiz college, France and Belgium (3) | `fx-92-plus-speciale-college` | `fx-92b-speciale-college` | `fx-92-speciale-college` | Only the 92+ has the Scratch-like algorithm mode. 92 is the earlier French model; 92B is the Belgian one. | 1 | 0.3 |
| ClassWiz DE X (Germany) (5) | `fx-991dex-cy251f` | `fx-87dex` | `fx-991dex`, `fx-82dex`, `fx-85dex` | 991DE X has more functions than 991EX. A and F are two ROM revisions. 82 and 85 byte-identical basic tier; 87 has its own image (62% shared content with 82). | 3 | 0.8 |
| ClassWiz AR X (Middle East, Arabic Africa) (4) | `fx-991arx` | - | `fx-570arx`, `fx-95arx`, `fx-82arx` | 570 byte-identical to 991. 95 and 82 are lower tiers. | 3 | 0.8 |
| ClassWiz CE X (Central Europe) and RS X (Serbia) (5) | `fx-991cex` | `fx-991rsx` | `fx-82cex`, `fx-85cex`, `fx-350cex` | 991CE X and 991RS X have the periodic table. 85 and 350 byte-identical basic tier, 82 a separate build. | 3 | 0.8 |
| ClassWiz SP X / X II (Spain, Portugal) (9) | `fx-991spx-2` | - | `fx-570spx`, `fx-570spx-2`, `fx-991spx`, `fx-82spx`, `fx-82spx-2`, `fx-85spx-2`, `fx-350spx`, `fx-350spx-2` | Two images for nine names. 570/991 X and X II byte-identical; 82/85/350 X and X II byte-identical basic tier. | 8 | 2.1 |
| ClassWiz Japan (3) | `fx-jp900` | - | `fx-jp700`, `fx-530az` | JP900 is the high-end model with the periodic table. JP700 is the lower model, 530AZ the school model. | 2 | 0.5 |
| ClassWiz SG X (Singapore) (1) | none | `fx-97sgx` | - | Single model for one market. | 0 | 0.0 |
| ClassWiz CW advanced (international, N. America) (3) | `fx-991cw` | - | `fx-991cw-ey005a`, `fx-9910cw` | 991CW: two images, EY-031A and EY-005A. 9910CW is the North American name; the image has no readable tag, so its edition is unknown. | 2 | 1.0 |
| ClassWiz CW China (2) | `fx-999cncw` | - | `fx-991cncw` | Chinese; CN CW keeps multi-statement and variable store characters. 999 is EY-028A, 991 is EY-027A. | 1 | 1.0 |
| ClassWiz CW Vietnam (1) | `fx-880btg` | - | - | Keeps CALC, has the periodic table. | 0 | 0.0 |
| ClassWiz CW Japan (1) | none | `fx-jp700cw` | - | Keeps CALC. | 0 | 0.0 |
| ClassWiz CW Germany (2) | none | `fx-810de-cw` | `fx-82decw` | 810DE CW against the basic 82DE CW. | 1 | 0.5 |
| ClassWiz CW Australia (1) | none | `fx-8200au` | - | Single model for one market. | 0 | 0.0 |
| ClassWiz CW Belgium and Graph Light (France) (2) | `graph-light` | `fx-92b-secondaire` | - | Graph Light is a different product: graphing on ClassWiz hardware. | 0 | 0.0 |
| fx-ES (2004) (2) | `fx-570es` | - | `fx-82es` | Byte-identical; only face and labels differ in the app. First Natural Display generation; under 40% shared content with ES PLUS. | 1 | 0.1 |
| ES PLUS advanced (international) (4) | `fx-570es-991esplus-2@991ES` | `fx-991esplus` | `fx-570es-991esplus-2@570ES`, `fx-570esplus` | 2nd edition is one image for 570 and 991. First edition: GY454 (570) and GY455 (991), 84% shared content. | 2 | 0.3 |
| ES PLUS basic (international) (8) | `fx-82es-85es-350esplus-2@82ES` | - | `fx-82es-85es-350esplus-2@85ES`, `fx-82es-85es-350esplus-2@350ES`, `fx-82esplus`, `fx-82esplus-black-330`, `fx-82esplus-white-330`, `fx-82esplus-black-30d`, `fx-82esplus-white-30d` | 2nd edition is one image for three names. The four trial cards are two images, each with a black and a white face. | 7 | 0.9 |
| ES PLUS North America (5) | `fx-115esplus-2` | `fx-300esplus-2`, `fx-55plus` | `fx-991esplusc`, `fx-991esplusc-2` | 991ES PLUS C (Canada) 2nd edition is byte-identical to 115ES PLUS (US). 300ES PLUS basic tier, fx-55 PLUS school model. | 2 | 0.3 |
| ES PLUS China (1) | none | `fx-82esplusa` | - | Simplified Chinese messages. | 0 | 0.0 |
| PLUS Australia (6) | `fx-82auplusii-2` | `fx-100auplus-2` | `fx-82auplusii`, `fx-100auplus`, `fx-82auplus-330`, `fx-82auplus-30d` | Newest edition of each kept; AU PLUS (first) appears only as two trial-disc images. | 4 | 0.5 |
| PLUS Vietnam (4) | `fx-570vnplus-2` | - | `fx-570vnplus`, `fx-500vnplus-330`, `fx-500vnplus-30d` | 570 is the advanced model, 500 the lower one. | 3 | 0.4 |
| PLUS Latin America (4) | none | `fx-570la-991la-plus-2@991LA` | `fx-570la-991la-plus-2@570LA`, `fx-82la-350la-plus-2@82LA`, `fx-82la-350la-plus-2@350LA` | Two images for four names; 77-78% shared content with the international 2nd editions. | 3 | 0.4 |
| PLUS Germany (5) | none | `fx-87deplus-2` | `fx-82deplus`, `fx-86deplus`, `fx-86deplus-330`, `fx-86deplus-30d` | Three tiers (82, 86, 87); 86 in three builds. | 4 | 0.5 |
| PLUS Indonesia (1) | none | `fx-991idplus-2` | - | Single model for one market. | 0 | 0.0 |
| PLUS South Africa (3) | none | `fx-991zaplus-2` | `fx-82zaplus-2`, `fx-82zaplus` | Advanced and basic; II is the later edition. | 2 | 0.3 |
| PLUS UK (1) | none | `fx-83gtplus` | - | Superseded by GT X, then GT CW. | 0 | 0.0 |
| PLUS Singapore (2) | none | `fx-95sgplus-30d` | `fx-95sgplus-330` | Two trial-disc builds. | 1 | 0.1 |
| College 2D+ (France, Belgium) (4) | none | `fx-92-2dplus` | `fx-92-2dplus-330`, `fx-92-2dplus-30d`, `fx-92b-2dplus-30d` | Three builds of the French model, one Belgian. | 3 | 0.4 |
| fx-5800P (1) | `fx-5800p` | - | - | Only key-programmable scientific Casio here. | 0 | 0.0 |
| fx-9860G first generation (SH-3) (4) | none | `fx-9860g` | `graph85-sd`, `graph85`, `9860` | GRAPH 85 = fx-9860G in France. graph85 and 9860 are emulator guests, not OS images. | 3 | 6.5 |
| fx-9860GII family (23) | `fx-9860gii-sd` | `fx-9860gii-sd-204`, `graph75-plus-e` | `fx-9860gii-sd-493a`, `fx-9860gii-sd-493a-204`, `fx-9860gii`, `fx-9860gii-204`, `fx-9860gii-495a`, `fx-9860gii-495a-204`, `fx-9860giis`, `fx-9860giis-204`, `fx-9860gau-plus`, `fx-9860gau-plus-204`, `fx-9860gau`, `fx-9860gau-204`, `graph75-plus`, `graph75-plus-204`, `graph75`, `graph75-204`, `graph95`, `graph95-204`, `graph95-493b`, `graph95-493b-204` | Most differ only in board ID and checksum (7 to 9 bytes). See text. | 20 | 67.5 |
| fx-9860GIII family (18) | `fx-9860giii` | - | `fx-9750giii`, `graph35e2`, `graph35e2-310`, `fx-9860giii-837a-371`, `fx-9860giii-838a-371`, `fx-9860giii-835a-370`, `fx-9860giii-837a-370`, `fx-9860giii-838a-370`, `fx-9860giii-835a-360`, `fx-9860giii-837a-360`, `fx-9860giii-838a-360`, `fx-9860giii-835a-350`, `fx-9860giii-837a-350`, `fx-9860giii-838a-350`, `fx-9860giii-835a-340`, `fx-9860giii-837a-340`, `fx-9860giii-838a-340` | 9750GIII and GRAPH 35+E II are the same 3.71 image here. Three boards of each OS share about 90% content. | 17 | 65.7 |
| fx-CG50 family (21) | `fx-cg50` | `fx-cg50-370` | `graph90e`, `cg-810f-380`, `graph90e-370`, `cg-810f-370`, `fx-cg50-360`, `graph90e-360`, `cg-810f-360`, `fx-cg50-350`, `graph90e-350`, `cg-810f-350`, `fx-cg50-340`, `graph90e-340`, `cg-810f-340`, `fx-cg50-330`, `graph90e-330`, `cg-810f-330`, `fx-cg50-320`, `graph90e-320`, `cg-810f-320` | GRAPH 90+E is byte-identical at all seven versions. The 810F board image shares 96% content. 3.70 avoids the 3.80 add-in crash. | 19 | 226.6 |
| fx-CG10/20 (Prizm) (10) | none | `cg-755a-312` | `cg-755f-312`, `cg-755a-311`, `cg-755f-311`, `cg-755d-310`, `cg-755f-310`, `cg-755d-200`, `cg-755d-104`, `cg-755d-103`, `cg-755a-102` | Board variants of the older colour model. 93% shared content with CG50 OS 3.20. | 9 | 107.3 |
| fx-CG100 family (9) | `fx-cg100-220` | - | `graph-math-plus-220`, `fx-1au-graph-220`, `fx-cg100-210`, `graph-math-plus-210`, `fx-1au-graph-210`, `fx-cg100-200`, `graph-math-plus-200`, `fx-1au-graph-200` | Three names are byte-identical at each version. | 8 | 95.4 |
| ClassPad II / fx-CP400 (7) | `classpad-02.01.7003.0000` | - | `classpad-02.01.7002.0000`, `classpad-02.01.7001.0000`, `classpad-02.01.6000.0000`, `classpad-02.01.5000.0000`, `classpad-02.01.2000.0000`, `classpad-02.01.1000.0000` | One product; fx-CP400 is the model number. 92-96% shared content. | 6 | 138.8 |
| ClassPad 330 PLUS (2) | `classpad-3103` | - | `classpad-3102` | Older monochrome CAS model, different hardware. | 1 | 23.5 |
| TI-30X MathPrint (3) | `ti-30x-pro-mathprint` | `ti-30x-plus-mathprint` | `ti-30x-prio-mathprint` | Three different models: only 31-38% shared content. | 1 | 0.3 |
| SR-50 family (3) | `sr-50` | - | `sr-50-early`, `sr-50a` | Early and later ROM give different rounding errors (local tests). SR-50A differs in 13% of bytes. | 2 | 0.0 |
| SR-51 family (3) | `sr-51a` | `sr-51-ii` | `sr-51` | 51 and 51A differ in 16% of bytes; 51-II is a redesign (39%). | 1 | 0.0 |
| SR-52, SR-56 (2) | `sr-52`, `sr-56` | - | - | Different programmables. | 0 | 0.0 |
| TI-42 MBA, TI-55, TI-57 (3) | `ti-42`, `ti-55`, `ti-57` | - | - | Three different models. | 0 | 0.0 |
| TI-58/59 (3) | `ti-59` | `ti-58c` | `ti-58` | TI-58 image is byte-identical to TI-59; the 58 has half the memory and no card reader. 58C has its own ROM and permanent memory. | 1 | 0.0 |
| TI Datamath (1) | `ti-datamath` | - | - | TI's four-function model; historical. | 0 | 0.0 |
| TI-73 Explorer (10) | `ti-73` | - | `ti-73-190`, `ti-73-185`, `ti-73-180`, `ti-73-160`, `ti-73-150`, `ti-73-140`, `ti-73-13007`, `ti-73-13004`, `ti-73-12017` | No documented reason found to keep an older version. | 9 | 4.7 |
| TI-83 Plus (11) | `ti-83-plus` | `ti-83-plus-se` | `ti-83-plus-118`, `ti-83-plus-117`, `ti-83-plus-116`, `ti-83-plus-115`, `ti-83-plus-114`, `ti-83-plus-113`, `ti-83-plus-112`, `ti-83-plus-110`, `ti-83-plus-103` | SE has the same OS 1.19 content in a larger, faster machine. 1.17 and 1.18 differ in 9 bytes. | 9 | 4.7 |
| TI-84 Plus (11) | `ti-84-plus`, `ti-84-plus-243` | - | `ti-84-plus-253mp`, `ti-84-plus-241`, `ti-84-plus-240`, `ti-84-plus-230`, `ti-84-plus-222`, `ti-84-plus-221`, `ti-84-plus-046`, `ti-84-plus-001`, `ti-84-plus-se` | 2.55MP for MathPrint, 2.43 for speed and stability. SE has the same OS 2.55MP content. 0.01 and 0.46 are pre-release numbers. | 9 | 10.5 |
| TI-84 Evo (1) | `ti-84-evo` | - | - | New machine, no relative here. | 0 | 0.0 |
| TI-85 (7) | `ti-85` | - | `ti-85-90`, `ti-85-80`, `ti-85-60`, `ti-85-50`, `ti-85-40`, `ti-85-30a` | CBL commands need 9.0 or later. 5.0 and 6.0 differ in 4 bytes. | 6 | 0.8 |
| TI-86 (4) | `ti-86` | - | `ti-86-14`, `ti-86-13`, `ti-86-12` | The unlabelled image is 1.6. | 3 | 0.8 |
| TI-89 (8) | `ti-89` | `ti-89-105` | `ti-89-208`, `ti-89-205200008`, `ti-89-205200007`, `ti-89-203`, `ti-89-201`, `ti-89-100` | 1.xx has no program size limit; 2.09 is the last. | 6 | 12.6 |
| TI-89 Titanium (3) | `ti-89-titanium` | - | `ti-89-titanium-301`, `ti-89-titanium-300` | 3.10 is the last. | 2 | 8.4 |
| TI-92 Plus and Voyage 200 (12) | `ti-voyage-200` | `ti-92-plus` | `ti-92-plus-208`, `ti-92-plus-205200008`, `ti-92-plus-205200007`, `ti-92-plus-203`, `ti-92-plus-105`, `ti-92-plus-100`, `ti-voyage-200-301`, `ti-voyage-200-209`, `ti-voyage-200-208`, `ti-voyage-200-207` | Voyage 200 is the later, larger QWERTY model. The two run the same AMS family. | 10 | 29.4 |
| HP-35 (2) | `hp-35`, `hp-35-early` | - | - | Early ROM has the famous e^(ln 2.02) = 2 bug. 8 KB each. | 0 | 0.0 |
| HP-45 (2) | `hp-45` | - | `hp-45-early` | One byte differs. The early ROM gives the reciprocal for STO divide and the negative for STO minus. | 1 | 0.0 |
| HP Classic, others (3) | `hp-55`, `hp-70`, `hp-80` | - | - | Different models. | 0 | 0.0 |
| HP Woodstock (5) | `hp-21`, `hp-22`, `hp-25`, `hp-27`, `hp-29c` | - | - | Different models. | 0 | 0.0 |
| HP Spice (8) | `hp-31e`, `hp-32e`, `hp-33c`, `hp-34c`, `hp-37e`, `hp-38c` | - | `hp-33e`, `hp-38e` | 33C is the 33E with permanent memory (95% shared content). 38E and 38C images share little content. | 2 | 0.0 |
| HP Voyager (5) | `hp-10c`, `hp-11c`, `hp-12c`, `hp-15c`, `hp-16c` | - | - | Different models. | 0 | 0.0 |
| HP-41 (3) | `hp-41cx` | `hp-41cv` | `hp-41c` | 41C and 41CV byte-identical (CV has more memory). CX adds functions and a clock. | 1 | 0.0 |
| HP 48S/SX (8) | `hp-48sx-j` | `hp-48sx` | `hp-48s`, `hp-48s-j`, `hp-48sx-d`, `hp-48sx-c`, `hp-48sx-b`, `hp-48sx-a` | 48S images byte-identical to 48SX E and J. J is the final ROM but breaks some old programs; E runs them. | 6 | 1.6 |
| HP 48G/G+/GX (7) | `hp-48gx` | - | `hp-48g`, `hp-48g-plus`, `hp-48gx-p`, `hp-48gx-m`, `hp-48gx-l`, `hp-48gx-k` | One ROM R image for three names. K to P have more documented bugs. | 6 | 3.1 |
| HP 38G/39G/40G (3) | `hp-40g` | `hp-38g` | `hp-39g` | 39G byte-identical to 40G; only the 40G shows the CAS key. 38G is the ancestor. | 1 | 1.0 |
| HP 49G (1) | `hp-49g` | - | - | Different model. | 0 | 0.0 |
| Sinclair Scientific (1) | `sinclair-scientific` | - | - | Only model. | 0 | 0.0 |

### Inferences
- Storing each distinct file once and pointing several cards at it would save 170.6 MB without removing a name. Whether the compiler already merges the repeated embedded files was not checked.
- Dropping a byte-identical twin loses only the name, face and key labels. Dropping a near twin on the "drop" list loses a market name or an older OS.
- The keep list favours the newest version, one card per real function set, and older versions only with a documented reason. "Optional" means a real difference that matters only to a certain market, exam or collector.
- Tier rankings inside a market (82 basic, 87 middle, 991 advanced) follow Casio's numbering. I did not compare full function lists for each market.

### Gaps
- No calculator was run for this work, so no function was tested.
- For models with "desktop" and "hardware" builds, I did not test which runs better. The desktop card is the default for fx-991EX, the hardware card for 580VN X, 991CN X and 991DE X. Swap them if testing says so.
- The local plus notes report that an identical image can still need its own key table, so check panels before merging cards.

## Casio scientific: how do the regional variants really differ?

### Takeaway
Within one market, 570/991 are one firmware and 82/85/350 are another; only the power source and label change. Across markets the firmware does differ in language and in a few functions. The ones with unique functions are SP X II, JP900, CE X, 92+ Spéciale Collège, 880BTG and 999CN CW.

### Cited Findings
- All regional ClassWiz X images share only about 50 to 62% of content with fx-991EX or with each other, except the identical twins, 991LA X / 570LA X (98%), 82LA X / 85CE X (72%) and 991CN X C / F (79%). — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)
- EX and DE X models have no multilingual messages. Other markets do. — [Wikipedia, V.P.A.M. calculators](https://en.wikipedia.org/wiki/Casio_V.P.A.M._calculators)
- QR code export is missing on CN X, 580VN X and 530AZ. The spreadsheet is missing on CN X and 580VN X. — [Wikipedia, V.P.A.M. calculators](https://en.wikipedia.org/wiki/Casio_V.P.A.M._calculators)
- The periodic table exists only on fx-JP900, fx-991CE X and fx-991RS X in the X series, and on fx-JP900CW and fx-880BTG in the CW series. — [Wikipedia, V.P.A.M. calculators](https://en.wikipedia.org/wiki/Casio_V.P.A.M._calculators)
- The Scratch-like algorithm mode exists only on fx-92+ Spéciale Collège. — [Wikipedia, V.P.A.M. calculators](https://en.wikipedia.org/wiki/Casio_V.P.A.M._calculators)
- fx-991DE X contains more functions than fx-991EX. — [Wikipedia, V.P.A.M. calculators](https://en.wikipedia.org/wiki/Casio_V.P.A.M._calculators)
- Casio lists 274 functions for fx-82EX and 350EX and 552 for fx-570EX and 991EX (search summary). — [Casio comparison page](https://edu.casio.com/products/cwiz/comparison.html), which returned 404 when opened
- fx-570SP X II adds Euclidean division, a product function, LCM, GCD, manual fraction simplification and a repeating-decimal bar compared with fx-991EX. Its languages are Spanish, Catalan, Basque and Portuguese. It has the same modes, including the spreadsheet. — [Eddie's Math and Calculator Blog](https://edspi31415.blogspot.com/2025/06/spotlight-casio-fx-570sp-x-ii-iberia.html)
- One owner reports that the SOLVE function of fx-991EX accepts derivatives and that fx-JP900 does not, although JP900 has more functions overall. — [HP Museum forum](https://www.hpmuseum.org/forum/thread-9743.html)
- fx-JP900 is the high-end ClassWiz for Japan; ROM revisions CY-243 A and F exist. The local image is CY-243F. — [Kobayashi lab ROM list](https://www.oit.ac.jp/rd/labs/kobayashi-lab/~yagshi/calculators/romversion.html), [local ClassWiz notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/classwiz/README.md)
- fx-580VN X: a Vietnamese retailer counts 521 functions against 453 for fx-570VN PLUS, with a Vietnamese interface (search summary). — [Hoang Ha Mobile](https://hoanghamobile.com/tin-tuc/may-tinh-580/)
- The fx-991LA X image has Spanish menu text. — [local 991LA X notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/fx-991lax/README.md)
- In the CW series, only CN CW keeps multi-statement and variable store characters. CALC was removed from most models except fx-880BTG and the JP CW series. — [Wikipedia, V.P.A.M. calculators](https://en.wikipedia.org/wiki/Casio_V.P.A.M._calculators)
- A second CW edition (2025 and 2026: 9910CW 2nd edition, CW+, CW II, CW Plus) brings back several functions that the first CW removed. — [Wikipedia, V.P.A.M. calculators](https://en.wikipedia.org/wiki/Casio_V.P.A.M._calculators)
- ES PLUS regional names: 82ES PLUS A is the Chinese model with simplified Chinese messages; 991ES PLUS C is the Canadian version of 115ES PLUS. — [Wikipedia, V.P.A.M. calculators](https://en.wikipedia.org/wiki/Casio_V.P.A.M._calculators)
- The ES PLUS 2nd editions of 570/991 and 82/85/350 share 78% and 77% with their Latin American versions. First editions share about 50 to 65% with each other. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)
- The 15 trial-disc cards are 13 distinct images from two ClassPad discs. The A and AW variants contain identical code with black and white artwork. — [local PLUS notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/plus/README.md)

### Inferences
- If only two ClassWiz X cards are wanted: fx-991EX for familiarity and fx-991SP X II for the larger function set.
- fx-991SP X and X II are the same file here, so the "II" card adds nothing in the app. Early SP X units used an older ROM (CY-252A in the local notes), which is not in the collection.
- fx-991CN X, 580VN X, 570VN PLUS and 82ES PLUS A are worth keeping mainly for Chinese and Vietnamese users.
- The CW images in the app appear to be first-edition ones. The tag of fx-9910CW could not be read, so its edition is unknown.

### Gaps
- I found no source for the exact function lists or menu languages of AR X, RS X, SG X, 991ID PLUS or 991ZA PLUS II. Their exam use is in another researcher's scope.
- 570VN PLUS against 991ES PLUS was not compared in detail.
- What changed between ROM letters (CY-239C to F, CY-251A to F, EY-005A to EY-031A) is not documented in anything I found.

## Casio graphing and ClassPad: which names and versions matter?

### Takeaway
Keep one card per hardware generation with its newest OS. fx-CG50 3.70 and fx-9860GII 2.04 are the only older Casio versions with a documented reason to stay.

### Cited Findings

**fx-CG50, GRAPH 90+E, "fx-CG50 series"**
- GRAPH 90+E is fx-CG50 for France: the images are byte-identical at all seven versions. The real units do identify themselves differently ("MODE EXAMEN" under the name). — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms), [Casio IB update page](https://edu.casio.com/download_service/download/ib/)
- "fx-CG50 series" is board 810F. Its exact retail identity is unverified. Its 3.80 shares 96% with 810A. — [local colour notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/color/README.md), [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)
- 3.80: official and third-party add-ins can crash with a TLB error on the second add-in started. Owners went back to 3.70. Developers suspected a menu bug in the OS. — [Cemetech](https://www.cemetech.net/forum/viewtopic.php?p=302537), [Planète Casio](https://www.planet-casio.com/Fr/forums/topic17319-1-crashs-des-addins-sur-os-380-fx-cg50-et-graph-90e-documentation.html)
- Casio describes 3.80 as improved USB communication. — [Casio UK](https://education.casio.co.uk/support/os-files/)
- The newest release is 3.81, which the collection does not have. — [Casio IB update page](https://edu.casio.com/download_service/download/ib/)
- Older steps: 3.30 a second exam mode and more Python, 3.40 the casioplot module, 3.50 a probability distribution app (search summary). — [Casio UK OS files](https://education.casio.co.uk/os-files/), [HP Museum forum](https://www.hpmuseum.org/forum/post-125886.html)

**fx-CG10/20**
- Board 755A is fx-CG10 and 755D is fx-CG20. — [WikiPrizm versions](https://prizm.cemetech.net/Versions_and_versioning/)
- 1.03 fixed a memory corruption bug and SOLVE freezes; 1.04 added automatic parentheses; 2.00 added vectors; 2.02 added exam mode. — [WikiPrizm versions](https://prizm.cemetech.net/Versions_and_versioning/)
- OS 3.12 shares 93% of its content with fx-CG50 3.20, and 72% with OS 1.02. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

**fx-CG100, GRAPH MATH+, fx-1AU GRAPH**
- One OS file serves all three names. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms), [local GRAPH MATH+ notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/graph-math-plus/README.md)
- Casio's manual says screen contents and their arrangement may differ on fx-1AU GRAPH, and its key markings use other colours. A Country setting also changes the screens. — [Casio manual](https://support.casio.com/global/en/calc/manual/fx-CG100_1AUGRAPH_en/JEAWSYqfrlpjrf.html)
- 2.10 added a linear implicit template, zoom in Modify mode, the discriminant, the E-CON5 app and automatic parentheses. — [Casio UK](https://education.casio.co.uk/support/os-files/os-files-os-files-cg100-os/)
- 2.20 is the current version. — [Casio IB update page](https://edu.casio.com/download_service/download/ib/)

**fx-9860G, GII and GIII**
- GII SD, GII, GRAPH 95, GRAPH 75(+) and AU(+) at the same OS and CPU differ in 7 to 9 bytes: the board ID and checksums. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms), [local GII notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/fx-9860gii/README.md)
- French units are translations of the same machines: GRAPH 85 is fx-9860G, GRAPH 75 and 95 are the GII models, AU PLUS is the Australian GII. — [Wikipedia, 9860 series](https://en.wikipedia.org/wiki/Casio_9860_series)
- There are two CPU generations. SH-3 boards stop at 2.08, SH-4 boards ("USB POWER GRAPHIC 2") reach 2.09 or 2.11. — [local GII notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/fx-9860gii/README.md), [Casio IB update page](https://edu.casio.com/download_service/download/ib/)
- 2.08 deletes the vector function from SH-3 models. On SH-4 models with 2.11, vectors are only disabled in exam mode. — [Casio IB update page](https://edu.casio.com/download_service/download/ib/)
- A community guide recommends 2.04 for SH-3 models because it has exact calculation, vectors, add-in support and 1.5 MB storage. It lists 2.09 without vectors. — [TI-Planet upgrade guide](https://tiplanet.org/forum/viewtopic.php?p=213041)
- fx-9860GIIs has no exact calculation, vectors or conversions in that guide. — [TI-Planet upgrade guide](https://tiplanet.org/forum/viewtopic.php?p=213041)
- GRAPH 75+E has the French exam mode, which leaves programs enabled. The generic mode disables them and expires after 12 hours. — [TI-Planet upgrade guide](https://tiplanet.org/forum/viewtopic.php?p=213041)
- GIII: one Casio update holds three boards (835A, 837A, 838A). No payload names a model, so which retail unit uses which board is unknown. — [local GIII notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/fx-9860giii/README.md)
- Three GIII boards at 3.71 share 90 to 91% of content. Board 835A 3.71 shares 93% with 3.70 and 81% with 3.40. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)
- A 2020 talk page lists small differences between 9860GIII and 9750GIII: a "math" input mode, implicit division priority and exam modes (search summary). — [Wikipedia talk page](https://en.wikipedia.org/wiki/Talk:Casio_9860_series)
- The `graph85` and `9860` cards are guests taken from old PC emulators, not OS updates. SD operation is unknown. — [local mono notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/mono/README.md)

**ClassPad**
- fx-CP400 is the model number of ClassPad II. The app's fx-CP400 card is 2.01.7003 and its ClassPad II cards are older versions of the same OS. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms), [catalog.rs](file:///D:/Github/repos/abusayed0206/super-calculator/app/src/catalog.rs)
- 2.01.7003 is the latest (December 2025), and 2.01.7002 changed the power-off screen to the new logo (search summary). — [Casio Education Australia](https://casioeducation.shriro.com.au/?p=9259), [Eddie's blog](https://edspi31415.blogspot.com/search/label/Casio%20fx-CP400?m=0)
- All seven versions share 92 to 96% of content. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

### Inferences
- Because GII images differ only by board ID, one GII SD card can stand for all 23 images except for three cases: OS 2.04, the SH-3 build and the French exam mode.
- fx-9860GII 2.04 is optional rather than "keep", because 2.11 seems to keep vectors outside exam mode. A quick test of the app's 2.11 card would settle this.
- The 3.80 add-in crash matters in the app only if it lets users install add-ins.
- The 9750GIII and GRAPH 35+E II cards cannot show their documented differences, because the app runs the same image for all three.

### Gaps
- No full Casio changelog was found for GIII 3.50 to 3.71, CG50 3.60 and 3.70, CG100 2.20 or ClassPad 2.01.1000 to 7001. Several Casio update pages now return 404.
- What board 755F and 810F are in retail terms is not known.
- I could not confirm whether the 2.09 "no vectors" statement of TI-Planet applies outside exam mode; Casio's page suggests a difference between SH-3 and SH-4.

## TI: which OS versions matter?

### Takeaway
Keep the newest version of each model, plus TI-84 Plus 2.43. TI-89 AMS 1.05 is a good optional extra for old games. No documented reason was found to keep the other versions of TI-73, TI-83 Plus, TI-85 or TI-86.

### Cited Findings

**TI-84 Plus**
- 2.21 was the first release, 2.30 added asymptote detection, 2.40 Press-To-Test, 2.53MP MathPrint and 2.55MP two statistics commands. 2.55MP is final. — [Wikipedia, TI-84 Plus series](https://en.wikipedia.org/wiki/TI-84_Plus_series)
- In a 31-vote poll of 2012, 64% chose 2.43 for stability and 25% 2.55MP for MathPrint. — [Cemetech](https://www.cemetech.net/forum/viewtopic.php?p=287402)
- One informal test: a BASIC loop took almost twice as long on 2.55MP as on the tester's own unit (search summary). A TI-68k developer called 2.53MP a step backwards for bugs against 2.43 (search summary). — [Cemetech](https://cemetech.net/forum/viewtopic.php?p=182203), [ticalc.org survey](https://ticalc.org/community/surveys/341.html)
- 2.55MP uses a flash page that earlier versions left free, which was expected to break some older programs. — [ticalc.org](https://www.ticalc.org/archives/news/articles/14/147/147111.html)
- 2.21 behaves and looks almost like the TI-83 Plus. — [WCC teaching page](https://courses.wccnet.edu/~palay/math160/opsys.htm)
- The 0.01 image starts as "TI-83 Plus Silver Edition 0.01". — [local TI Z80 notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/ti-z80/README.md)
- 2.53MP and 2.55MP share 46%; 2.43 and 2.55MP share 38%. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

**TI-83 Plus**
- 1.13 added Silver Edition support and speed calls for programs; 1.15 added keyboard support (search summary). — [TI developer addendum](https://education.ti.com/html/eguides/discontinued/computer-software/EN/SDK-TI-83-Developer-Guide-Addendum_EN.pdf), [ticalc.org](https://www.ticalc.org/archives/news/articles/4/48/48785.html?p=2)
- A forum post cites WikiTI for no known differences between 1.16, 1.17 and 1.18 (search summary; the page was behind a bot check). Locally 1.17 and 1.18 differ in 9 bytes, while 1.16 differs from both in 9.9%. — [Omnimaga](https://www.omnimaga.org/other-calculator-discussion-and-news/the-infamous-83-os-1-17), [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)
- The Silver Edition differs in hardware: 1.5 MB archive and a 15 MHz processor against 160 KB and 6 MHz. — [TI-Basic Developer](https://tibasicdev.github.io/thecalcs.html)

**TI-89, TI-92 Plus, Voyage 200** — all from [Ultimate TI FAQ, TI-89](https://www.ocf.berkeley.edu/~pad/faq/ti89.html)
- AMS 1.00 (TI-89): probably the best compatibility with games, no program size limit, runs only on HW1.
- AMS 1.05: runs on HW1 and HW2, also no size limit. Many programs failed at its release because a memory address moved.
- AMS 2.03: 8K program limit, archive recovery. AMS 2.04: 24K limit, a crash bug with archived BASIC programs. AMS 2.05: fixes that bug.
- AMS 2.07 and 2.08: icon desktop and clock, practically the same. AMS 2.09: minor update for TI-Navigator.
- AMS 3.00: first Titanium version, 64K limit. 3.01 and 3.10: updates whose early compatibility problems were solved.
- Many old programs fail on the Titanium because of its hardware, not its AMS. HW2 is faster than HW1; HW3 is the Titanium.
- The FAQ advises against changing to an older AMS to fix programs, because some programs need a newer one.

**TI-85 and TI-86**
- TI-85: ZShell 4.0 supports every version except 2.0, and the patched ROM calls adapt to each version. — [Ultimate TI FAQ, TI-85](https://www.ocf.berkeley.edu/~pad/faq/ti85.html)
- TI-85: CBL commands need ROM 9.0 or later (search summary). — [ticalc.org mail archive](https://ticalc.org/archives/oldmail/calc-ti/1996_November/msg00578.html)
- TI-86: 1.3 fixed some bugs of 1.2, and later changes were called minimal (search summary). — [ticalc.org](https://ticalc.org/archives/oldmail/assembly-86/1997_September/msg00386.html), [ticalc.org](https://ticalc.org/archives/oldmail/calc-ti/1998_September/msg00302.html)

**TI-58 and TI-59**
- Same ROM image. The app separates them by a hardware setting. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms), [vintage crate](file:///D:/Github/repos/abusayed0206/super-calculator/crates/vintage/src/lib.rs)
- TI-58 is a TI-59 without card reader and with half the memory. The 58C keeps its program without power (search summary). — [Wikipedia](https://en.wikipedia.org/wiki/TI-59_/_TI-58)

### Inferences
- TI-84 Plus 2.43 is the best single "classic" version: the last one before MathPrint and the one hobbyists preferred. It also stands in for 2.21 to 2.41.
- TI-89 1.05 is a safer old choice than 1.00, because it has no size limit and is not tied to HW1.
- The two Silver Editions add only speed and storage, so they matter only if the app emulates those differences.

### Gaps
- WikiTI's version pages could not be found, so TI-73 changes and most TI-83 Plus changes are undocumented here.
- The app's TI-89 hardware version was not checked. If it emulates HW2, AMS 1.00 may still be of doubtful value.

## HP: which ROM revisions matter?

### Takeaway
Keep the final ROM of each machine, plus the early HP-35 for its famous bug. HP 48SX ROM E is a reasonable extra, because the final ROM J breaks some old programs.

### Cited Findings

**HP-35 and HP-45**
- The early HP-35 returns 2 for e^(ln 2.02). HP had sold 25,000 units by then and offered replacements; fewer than a quarter came back. — [HP Museum](https://www.hpmuseum.org/hp35.htm)
- The app's early image shows exactly this fault and the later one gives 2.02. — [local vintage notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/vintage/README.md)
- Both HP-45 versions went into production, according to the author of the Nonpareil simulator. One known version gives the negative result for STO minus and the reciprocal for STO divide. The cause is one word, ROM 4 word 146. — [HP Museum forum](https://www.hpmuseum.org/forum/thread-19853.html)
- The two local HP-45 images differ in one byte at 0x924, which is ROM 4 word 146. The early one branches to word 142 (the faulty path) and the later one to word 143. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

**HP 48S/SX** — [HP48 FAQ section 3](https://www.hpcalc.org/hp48/docs/faq/48faq-3.html)
- The S lacks only the SX card slots. ROM A can clear memory and rounds in DEFINE. A to C invert matrices of 8x8 or larger wrongly. A to D have complex-number and archive bugs.
- J is the final ROM: a faster equation writer, faster graphics scrolling and fixes. It also moved undocumented entry points, so some old programs do not run on it.

**HP 48G/G+/GX** — [HP48 FAQ section 3](https://www.hpcalc.org/hp48/docs/faq/48faq-3.html)
- G has 32 KB of memory and no slots. The G+ (1998) is a G with 128 KB and always ROM R.
- K has port bugs, L and M can lose all memory in one situation, M and P have further crashes. R is final but still has a few bugs, such as FFT on matrices.
- Programs that use system calls written for S/SX often fail on G/GX, so both generations deserve a card.

**Others**
- 39G and 40G share one ROM, which tells them apart by the infrared input. Only the 40G offers the CAS key. — [local HP notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/saturn/README.md)
- 48S and 48SX behave the same in the emulator, as do 48G+ and 48GX, because cards are not emulated. — [local HP notes](file:///D:/Github/repos/abusayed0206/calcrev/calculators/saturn/README.md)
- 33E and 33C share 95% of content. — [measured locally](file:///D:/Github/repos/abusayed0206/super-calculator/roms)

### Inferences
- HP-35 early is the only HP revision with wide historical interest. HP-45 early is a curiosity at 8 KB; it is in the drop list only to shorten the menu.
- The HP-41CV is optional: it is the 41C with more memory, and the CX is a superset.
- ROM E can stand for A to D. It is the last version before J and shares 95 to 99% of content with them.

### Gaps
- HP 48S ROM F is reported to exist but is not in the collection.
- I found no document that lists what changed between SR-50 and SR-50 early. Local tests show only different rounding.
- HP-38E and HP-38C are functionally close by reputation, but their images differ strongly. No function comparison was made.
