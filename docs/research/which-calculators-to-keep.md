# Keep 53 calculators, hide the rest

**Show 53 calculators in the main list, put 60 more images under "More", and hide the other 227. Do not delete any calculator yet.** The three groups cover all 340 images exactly once. Hiding costs nothing, because 46 of the 340 files are exact copies and most of the rest are old versions or regional names. Storing each different file once cuts the ROM data from 980.8 MB to 810.3 MB without losing a single name. If you also want a smaller app, take out only the old system versions of six Casio graphing and ClassPad families: that brings it to 274.2 MB. On the handheld, change three of the 19: **fx-82DE CW becomes fx-810DE CW, TI-30X Pro MathPrint becomes TI-30X Prio MathPrint, and SR-50A becomes fx-580VN X.** No calculator was run for this research. The choices rest on file comparison, published exam lists and weak demand signals. Exam lists cover physical calculators, so neither the app nor a home-built handheld would normally be allowed in an exam.

## Clean up without loss before deleting anything

Your collection is less varied than it looks. **The 340 images are only 294 different files** ([measured 26 December 2026](file:///D:/Github/repos/abusayed0206/super-calculator/roms)). The fx-991EX (desktop build) and fx-570EX are the same file. So are fx-CG50 and GRAPH 90+E at all seven versions, and fx-CG100, GRAPH MATH+ and fx-1AU GRAPH at all three. The app code also already puts versions with the same name on one card, so the long list comes mostly from its 180 names.

| Step | What happens | ROM data left | What you lose |
|---|---|---:|---|
| Today | Nothing | 980.8 MB | - |
| **1. Store each file once** | Several names point to one file | **810.3 MB** | Nothing |
| **2. Shorten the list** | 53 in the main list, 60 under "More", 227 hidden but searchable | 810.3 MB | Nothing |
| 3. Only if size matters | Remove 63 old or near-duplicate files from fx-CG50, fx-CG10/20, fx-CG100, fx-9860GII, fx-9860GIII and ClassPad II | **274.2 MB** | Old Casio system versions, plus the exact files behind a few names such as GRAPH 75 and GRAPH 95 |
| 4. Not recommended | Also remove every other hidden file | 157.4 MB | The own firmware of 45 names |

**Do steps 1 and 2 now.** Step 3 is real removal, so keep a backup of those files. Step 4 saves only another 117 MB and costs far more variety. These are raw ROM sizes. I did not measure how much the download shrinks, because the release is compressed and the compiler may already merge equal files.

Keep a separate entry for each name even when two names share a file. An identical image can still need [its own key table](file:///D:/Github/repos/abusayed0206/calcrev/calculators/plus/README.md), and settings differ too: the TI-58 and TI-59 share a ROM but [differ by a hardware setting](file:///D:/Github/repos/abusayed0206/super-calculator/crates/vintage/src/lib.rs).

**My list changes the earlier measured totals only slightly.** The family notes had 75 keep, 37 optional and 228 drop. The final split is 53, 60 and 227.

| Final decision | Images | Names | MB |
|---|---:|---:|---:|
| Keep (main list) | 53 | 53 | 77.0 |
| Optional ("More") | 60 | 59 | 80.4 |
| Hide | 227 | see below | 823.4 |
| Total | 340 | 180 | 980.8 |

Keep and optional together are 113 images, 106 names and 157.4 MB (the notes had 112 images and 156.0 MB). Of the 227 hidden images, 29 are exact copies of something you keep, 134 are other versions or builds of a model you keep, and 64 are other names with their own file. In the app, 27 of the hidden names lose nothing at all, because their exact file stays in use.

## Exam lists and demand decide the main list

**For Bangladesh, fx-991EX, fx-991CW and fx-991ES PLUS are the clear top three.** All three are on the [eight-model list for SSC 2026](https://en.prothomalo.com/youth/education/2637wakhk0), the [BUET 2026-27 list](https://eduupdatesbd.com/bn/news/buet-admission-2026-27-acceptable-calculators) and the [RUET 2025-26 prospectus](https://admission.ruet.ac.bd/notices/prospectus/en-prospectus-2025-26.pdf). The plain fx-991ES you used is on those lists too, but the app has no entry with that name. The fx-570ES is the closest relative here, so it stays.

**For Germany, keep fx-810DE CW, fx-991DE X, fx-87DE X, TI-30X Prio MathPrint and ClassPad II.** The education ministers' body, KMK, lists fx-810DE CW as [its only checked Casio](https://www.kmk.org/themen/allgemeinbildende-schulen/bildungswege-und-abschluesse/sekundarstufe-ii-gymnasiale-oberstufe-und-abitur.html), next to the TI-30X Prio. Its page says the common rules start with the Abitur of 2032. [Casio's October 2025 table](https://www.casio-education.de/wp-content/uploads/2025/11/Uebersicht-zugelassener-digitaler-Hilfsmittel-von-CASIO.pdf) still says 2030, so I follow KMK. The fx-87DE X fits today's rules in most states. The fx-991DE X is stronger for university, but not everywhere: [Cologne's economics faculty](https://wiso.uni-koeln.de/en/faculty/managing-board/central-faculty-administration/examination-office/2015-2021-examination-regulations/information-about-examinations/aids/calculators) allows it and [an Erfurt chair](https://www.uni-erfurt.de/fileadmin/fakultaet/staatswissenschaften/Wirtschaftswissenschaften/Mikrooekonomie/Koenigstein_Taschenrechner_Stand_2026.pdf) bans it.

**Other countries justify one or two models each.** Vietnam's [2022 ministry list](https://hoatieu.vn/phap-luat/cac-loai-may-tinh-duoc-mang-vao-phong-thi-thpt-quoc-gia-2015-95175) names fx-570VN PLUS, fx-580VN X and fx-880BTG. New South Wales [lists](https://www.nsw.gov.au/education-and-training/nesa/hsc/2027-rules-and-procedures/approved-calculators) fx-82AU PLUS II, fx-8200 AU and TI-30X Plus MathPrint for 2027. Singapore [accepts fx-97SG X until 2028](https://file.go.gov.sg/seab-approvedcalculators.pdf). In Spain, fx-82SP X II is on [Madrid's strict 2026 list](https://www.ucm.es/file/calculadoras-permitidas-pau-2026?ver), while fx-991SP X II has more functions. The fx-991CN X stays as the main Chinese model, but the evidence for it is only search extracts, so treat that as unconfirmed.

**Demand supports the same core.** In a [worldwide Google Trends chart](https://trends.google.com/trends/explore?date=today%2012-m&q=fx-991EX,fx-991CW,TI-84%20Plus,TI-89,HP%2048GX&hl=en), TI-84 Plus averaged 28, fx-991CW 9 and fx-991EX 7. Trends is noisy and regional, and the Walmart figures I used are US only. App installs say more about old HP machines: [Droid48](https://play.google.com/store/apps/details?id=org.ab.x48&hl=en&gl=US), an HP 48 emulator, has over one million, although HP 48GX scored 0 in that Trends chart.

**Among vintage models, the milestones go in the main list and the rest go under "More".** The [HP-35](https://www.hpmuseum.org/hp35.htm) was the first pocket scientific calculator, the [HP-15C](https://www.hpmuseum.org/hp15.htm) the first with built-in complex and matrix maths, and the [HP-34C](https://www.hpmuseum.org/hp34.htm) the first with a solver and integration. These files are tiny, so deleting them would save almost nothing.

## Where the notes disagreed

| Question | Decision | Why |
|---|---|---|
| GRAPH MATH+ or fx-1AU GRAPH as separate models? | Keep one file, `fx-cg100-220`, and all three names | Measured: identical files. Casio says [screens may differ on the fx-1AU GRAPH](https://support.casio.com/global/en/calc/manual/fx-CG100_1AUGRAPH_en/JEAWSYqfrlpjrf.html), and a Country setting changes them |
| fx-9750GIII, GRAPH 35+E II or fx-9860GIII? | Keep `fx-9860giii`; the other two become names for it | Measured: the same 3.71 file. The exam lists name all three, so keep the names visible. The app cannot show the small differences between the real machines |
| fx-CG50 now that fx-CG100 exists? | Keep both | Different generations. fx-CG50 is on the [IB's 2026 list](https://www.lo3.gdynia.pl/wp-content/uploads/2026/05/Use-of-calculators.pdf), so students can still use it |
| HP-45 early ROM? | Hide it | One byte differs. It gives [wrong results for STO minus and STO divide](https://www.hpmuseum.org/forum/thread-19853.html), which users would report as an app bug. The early HP-35 stays under "More" because its bug is famous |
| SR-50 or SR-50A? | Keep `sr-50` in the app; neither on the handheld | See below |
| TI-30X Prio, Pro or Plus? | Keep all three in the app | Measured: they share only 31 to 38% of their content |
| All small HP and TI models? | Optional, not dropped | They are different machines and take almost no space |

**The SR-50 and SR-50A are close to the same calculator.** The Datamath museum describes the SR-50A of March 1975 as a cheaper build whose [only advantage over early SR-50s is higher precision](https://www.datamath.org/Sci/WEDGE/SR-50A.htm). Their ROMs differ in 13% of bytes (measured). The app's SR-50 card already uses the later SR-50 ROM, so that precision gap is probably smaller here (inferred). The SR-50 is the original 1974 name, so it is the one to show.

## Change three of the 19 handheld models

**Memory rules out the graphing Casios.** The board has 32 MB. The project's own measurements show about 42 MB for every Casio graphing model, colour or monochrome, and about 88 MB for ClassPad. The fx-CG50 and fx-9750GIII would suit an English-speaking exam set, but they cannot run there. The TI-84 Evo is different: it needs about 20 MB, but your developer guide limits it to PC, web and Raspberry Pi, so it stays out.

| # | Model | Image | Change and reason |
|---:|---|---|---|
| 1 | fx-991CW | `fx-991cw` | Stays: current mainstream Casio |
| 2 | fx-991EX | `fx-991ex` | Stays: discontinued, but many still prefer its menus |
| 3 | fx-991ES PLUS | `fx-570es-991esplus-2` | Stays: on every Bangladesh list checked |
| 4 | fx-991DE X | `fx-991dex-cy251f` | Stays: strongest German search signal |
| 5 | **fx-810DE CW** | `fx-810de-cw` | **New, replaces fx-82DE CW** |
| 6 | **fx-580VN X** | `fx-580vnx` | **New, replaces SR-50A** |
| 7 | **TI-30X Prio MathPrint** | `ti-30x-prio-mathprint` | **New, replaces TI-30X Pro** |
| 8 | fx-5800P | `fx-5800p` | Stays: the only programmable scientific Casio here |
| 9 | TI-84 Plus | `ti-84-plus` | Stays: strongest demand of all |
| 10 | TI-89 Titanium | `ti-89-titanium` | Stays: computer algebra |
| 11 | HP 48GX | `hp-48gx` | Stays: largest vintage emulator audience |
| 12 | HP 49G | `hp-49g` | Stays: HP's own algebra system; the weakest HP here |
| 13 | HP-12C | `hp-12c` | Stays: financial, still sold |
| 14 | HP-15C | `hp-15c` | Stays: on sale again as a Collector's Edition |
| 15 | HP-16C | `hp-16c` | Stays: for programmers, reissued in 2026 |
| 16 | HP-41CX | `hp-41cx` | Stays: the fullest HP-41 |
| 17 | TI-59 | `ti-59` | Stays: the peak of TI's LED programmables |
| 18 | HP-35 | `hp-35` | Stays: the first of its kind |
| 19 | Sinclair Scientific | `sinclair-scientific` | Stays: unique, but explain that its wrong answers are real |

**fx-82DE CW to fx-810DE CW.** This is the clearest swap. Both are German CW models, but only the 810 is on the KMK list. In [German Google Trends](https://trends.google.com/trends/explore?date=today%2012-m&geo=DE&q=fx-991DE%20X,fx-991DE%20CW,fx-82DE%20CW,fx-87DE%20X,TI-30X%20Pro%20MathPrint&hl=en) the 82DE CW scored 1 against 52 for the fx-991DE X. Each uses about 1.1 MB of memory in the app.

**TI-30X Pro to TI-30X Prio.** Only the Prio is on the KMK list. The Pro has no measurable search signal, and the stronger scientific role is already filled by the fx-991 models. If you care more about functions than about German school rules, keep the Pro; this swap is a preference, not a correction.

**SR-50A to fx-580VN X.** The HP-35 already covers the early scientific calculator. The fx-580VN X has its own firmware and is on both Vietnam's list and Cologne's. It also has a small search signal, [7 against 49 for the fx-991EX](https://trends.google.com/trends/explore?date=today%2012-m&q=fx-991EX,fx-580VN%20X,fx-991CN%20X,fx-991DE%20X,fx-5800P&hl=en). Its weak point is the Vietnamese interface. **If the handheld is mainly for you, choose fx-300ES PLUS instead.** It searches almost as well as the fx-991EX ([13 against 14](https://trends.google.com/trends/explore?date=today%2012-m&q=fx-991EX,fx-83GT%20X,fx-85GT%20X,fx-300ES%20PLUS,fx-82AU%20PLUS&hl=en)), but it is a basic relative of the fx-991ES PLUS. I left out the fx-115ES PLUS for the same reason: it largely repeats the fx-991ES PLUS.

The new models should fit. In the project's own Linux measurements, the Prio uses the same 0.9 MB as the Pro, and the fx-580VN X also needs about 0.9 MB. **None of the three has been tested on the handheld target.** The bigger risk is an existing model: your guide measured the TI-84 Plus at up to 3,472 million instructions per second, while one core manages at most 400 million. Fix that before buying the board.

## Missing models worth knowing about

Finding more ROMs is not planned, so this is only a record of the gaps, ranked by my judgement.

| Rank | Missing model | Why it matters |
|---:|---|---|
| 1 | fx-82MS, fx-100MS, fx-570MS, fx-991MS | Four of the [eight models on Bangladesh's SSC list](https://en.prothomalo.com/youth/education/2637wakhk0) |
| 2 | TI-84 Plus CE and CE Python | The only TI graphing models [Singapore accepts from 2027](https://file.go.gov.sg/seab-approvedcalculators.pdf); [3,087 Walmart reviews](https://www.walmart.com/search?q=graphing+calculator&sort=best_seller) |
| 3 | fx-991DE CW and fx-87DE CW | On [Casio Germany's current page](https://www.casio.com/de/scientific-calculators/) |
| 4 | TI-Nspire CX II, with and without CAS | [Approved CAS in Victoria](https://www.vcaa.vic.edu.au/assessment/vce/approved-technology); the main rival to ClassPad in Germany |
| 5 | fx-83GT CW and fx-85GT CW | The newer UK and Irish school models |
| 6 | TI-36X Pro, TI-30XS MultiView and TI-30XIIS | [Popular US scientifics](https://www.walmart.com/search?q=scientific+calculator&sort=best_seller) |
| 7 | HP-42S | An enthusiast favourite; [Free42](https://play.google.com/store/apps/details?id=com.thomasokken.free42&hl=en&gl=US) already offers it without an HP ROM |
| 8 | HP-65 or HP-67 | The biggest historical gap |

## Conclusion

The collection's problem is labelling more than quantity. Once regional names point to shared files, you can keep nearly everything and still show a short list. The choices I am least sure of are fx-580VN X, TI-30X Prio and HP 49G on the handheld, because they depend on who will use it.

Before you change anything, test two points the files cannot settle. Does each hidden name still get the right keys when it shares a file? And does fx-9860GII 2.11 keep its vector function outside exam mode? If it does, version 2.04 can be hidden too.

## Full decision for all 340 images

"MB hidden" counts each card's file, including copies. In the "Hide" column, **=** means an exact copy of a file you keep, **v** means another version or build of a model you keep, and **r** means another name or model with its own file. Four ids cover several names, so the part after `@` says which name is meant. The grouping follows the 70 families in the notes, and a script confirmed that each image appears once. The "why" column is my judgement from the evidence above and in the notes.

| Family (images) | Keep | Optional | Hide | Why | MB hidden |
|---|---|---|---|---|---:|
| ClassWiz EX advanced (international) (3) | `fx-991ex` | - | `fx-570ex` =, `fx-991ex-hardware` v | Two EX names, one file. The third card is another build of the same model. | 0.5 |
| ClassWiz EX basic (international, UK) (6) | `fx-82ex`, `fx-85gtx` | - | `fx-85ex` =, `fx-350ex` =, `fx-82ex-cy230e` v, `fx-83gtx` r | 82EX for the basic tier. 85GT X is accepted in the UK and Ireland and has its own ROM. | 1.0 |
| ClassWiz LA X (Latin America) (4) | - | `fx-570lax` | `fx-991lax` r, `fx-82lax` r, `fx-350lax` r | Spanish menus. 570LA X comes from an official emulator package; 991LA X shares 98% of its content. | 0.8 |
| ClassWiz CN X (China) (5) | `fx-991cnx-f` | - | `fx-82cnx` r, `fx-991cnx` v, `fx-991cnx-c` v, `fx-350cnx` r | Newest hardware build. The basic tier has no evidence of its own. | 1.0 |
| ClassWiz VN X (Vietnam) (2) | `fx-580vnx` | - | `fx-580vnx-desktop` v | On the ministry's named list. | 0.3 |
| ClassWiz college, France and Belgium (3) | `fx-92-plus-speciale-college` | - | `fx-92b-speciale-college` r, `fx-92-speciale-college` r | Only model with the Scratch-like algorithm mode. | 0.5 |
| ClassWiz DE X (Germany) (5) | `fx-991dex-cy251f`, `fx-87dex` | - | `fx-991dex` v, `fx-82dex` r, `fx-85dex` r | 991 for university, 87 for today's Abitur rules in most states. | 0.8 |
| ClassWiz AR X (Middle East, Arabic Africa) (4) | - | `fx-991arx` | `fx-570arx` =, `fx-95arx` r, `fx-82arx` r | Only full Arabic model; no official exam list found. | 0.8 |
| ClassWiz CE X (Central Europe) and RS X (Serbia) (5) | - | `fx-991cex`, `fx-991rsx` | `fx-82cex` r, `fx-85cex` r, `fx-350cex` r | Periodic table, but no demand or exam evidence found. | 0.8 |
| ClassWiz SP X / X II (Spain, Portugal) (9) | `fx-991spx-2`, `fx-82spx-2` | - | `fx-570spx` =, `fx-570spx-2` =, `fx-991spx` =, `fx-82spx` =, `fx-85spx-2` =, `fx-350spx` =, `fx-350spx-2` = | 991 has the most functions; 82 is legal in all of Spain. | 1.8 |
| ClassWiz Japan (3) | - | `fx-jp900` | `fx-jp700` r, `fx-530az` r | Has the periodic table; no exam rule found. | 0.5 |
| ClassWiz SG X (Singapore) (1) | `fx-97sgx` | - | - | On Singapore's list to 2028. | 0.0 |
| ClassWiz CW advanced (international, N. America) (3) | `fx-991cw` | `fx-9910cw` | `fx-991cw-ey005a` v | Current mainstream model. 9910CW is the US edition. | 0.5 |
| ClassWiz CW China (2) | - | `fx-999cncw` | `fx-991cncw` r | Chinese CW, one is enough. | 1.0 |
| ClassWiz CW Vietnam (1) | `fx-880btg` | - | - | On Vietnam's list; keeps CALC and has the periodic table. | 0.0 |
| ClassWiz CW Japan (1) | - | `fx-jp700cw` | - | Newer Japanese interface. | 0.0 |
| ClassWiz CW Germany (2) | `fx-810de-cw` | `fx-82decw` | - | 810DE CW is on the KMK list; 82DE CW is a basic sibling. | 0.0 |
| ClassWiz CW Australia (1) | `fx-8200au` | - | - | On the NSW 2027 list. | 0.0 |
| ClassWiz CW Belgium and Graph Light (France) (2) | `graph-light` | `fx-92b-secondaire` | - | Graph Light is a different product; 92B Secondaire is Belgian. | 0.0 |
| fx-ES (2004) (2) | `fx-570es` | - | `fx-82es` = | First Natural Display generation, the closest thing here to your fx-991ES. | 0.1 |
| ES PLUS advanced (international) (4) | `fx-570es-991esplus-2@991ES` | `fx-991esplus` | `fx-570es-991esplus-2@570ES` =, `fx-570esplus` v | 2nd edition stands for 570 too. First edition is a separate ROM. | 0.3 |
| ES PLUS basic (international) (8) | `fx-82es-85es-350esplus-2@82ES` | - | `fx-82es-85es-350esplus-2@85ES` =, `fx-82es-85es-350esplus-2@350ES` =, `fx-82esplus` v, `fx-82esplus-black-330` r, `fx-82esplus-white-330` r, `fx-82esplus-black-30d` r, `fx-82esplus-white-30d` r | One file, three names. | 0.9 |
| ES PLUS North America (5) | `fx-115esplus-2`, `fx-300esplus-2` | `fx-55plus` | `fx-991esplusc` v, `fx-991esplusc-2` = | 115 is on the NCEES list; 300 is the US school model. | 0.3 |
| ES PLUS China (1) | - | `fx-82esplusa` | - | Chinese messages. | 0.0 |
| PLUS Australia (6) | `fx-82auplusii-2` | `fx-100auplus-2` | `fx-82auplusii` v, `fx-100auplus` v, `fx-82auplus-330` r, `fx-82auplus-30d` r | 82AU PLUS II is on the NSW list; 100AU PLUS too, but it overlaps. | 0.5 |
| PLUS Vietnam (4) | `fx-570vnplus-2` | - | `fx-570vnplus` v, `fx-500vnplus-330` r, `fx-500vnplus-30d` r | Named on Vietnam's list. | 0.4 |
| PLUS Latin America (4) | - | - | `fx-570la-991la-plus-2@991LA` r, `fx-570la-991la-plus-2@570LA` r, `fx-82la-350la-plus-2@82LA` r, `fx-82la-350la-plus-2@350LA` r | Two generations old; 570LA X covers the region. | 0.5 |
| PLUS Germany (5) | - | `fx-87deplus-2` | `fx-82deplus` r, `fx-86deplus` r, `fx-86deplus-330` r, `fx-86deplus-30d` r | Still on Casio Germany's page; replaced for most users by 87DE X. | 0.5 |
| PLUS Indonesia (1) | - | `fx-991idplus-2` | - | One market, no evidence either way. | 0.0 |
| PLUS South Africa (3) | - | `fx-82zaplus-2`, `fx-991zaplus-2` | `fx-82zaplus` r | Retail evidence only, seen as search extracts. | 0.1 |
| PLUS UK (1) | - | `fx-83gtplus` | - | Accepted in Ireland; replaced by GT X. | 0.0 |
| PLUS Singapore (2) | - | `fx-95sgplus-30d` | `fx-95sgplus-330` v | Singapore: "previously approved, still can be used". | 0.1 |
| College 2D+ (France, Belgium) (4) | - | - | `fx-92-2dplus` r, `fx-92-2dplus-330` r, `fx-92-2dplus-30d` r, `fx-92b-2dplus-30d` r | Replaced by the 92+. | 0.5 |
| fx-5800P (1) | `fx-5800p` | - | - | The only programmable scientific Casio here. | 0.0 |
| fx-9860G first generation (SH-3) (4) | - | `fx-9860g` | `graph85-sd` r, `graph85` r, `9860` r | Oldest OS generation; still usable in Queensland and Singapore. | 6.5 |
| fx-9860GII family (23) | - | `fx-9860gii-sd`, `fx-9860gii-sd-204`, `graph75-plus-e`, `fx-9860giis` | `fx-9860gii-sd-493a` v, `fx-9860gii-sd-493a-204` v, `fx-9860gii` r, `fx-9860gii-204` r, `fx-9860gii-495a` r, `fx-9860gii-495a-204` r, `fx-9860giis-204` v, `fx-9860gau-plus` r, `fx-9860gau-plus-204` r, `fx-9860gau` r, `fx-9860gau-204` r, `graph75-plus` r, `graph75-plus-204` r, `graph75` r, `graph75-204` r, `graph95` r, `graph95-204` r, `graph95-493b` r, `graph95-493b-204` r | Replaced by GIII. Four real differences survive: newest OS, 2.04, French exam mode, and GIIs (Singapore to 2027). | 64.9 |
| fx-9860GIII family (18) | `fx-9860giii` | - | `fx-9750giii` =, `graph35e2` =, `graph35e2-310` v, `fx-9860giii-837a-371` v, `fx-9860giii-838a-371` v, `fx-9860giii-835a-370` v, `fx-9860giii-837a-370` v, `fx-9860giii-838a-370` v, `fx-9860giii-835a-360` v, `fx-9860giii-837a-360` v, `fx-9860giii-838a-360` v, `fx-9860giii-835a-350` v, `fx-9860giii-837a-350` v, `fx-9860giii-838a-350` v, `fx-9860giii-835a-340` v, `fx-9860giii-837a-340` v, `fx-9860giii-838a-340` v | One 3.71 file for three names. | 65.7 |
| fx-CG50 family (21) | `fx-cg50` | `fx-cg50-370` | `graph90e` =, `cg-810f-380` v, `graph90e-370` =, `cg-810f-370` v, `fx-cg50-360` v, `graph90e-360` v, `cg-810f-360` v, `fx-cg50-350` v, `graph90e-350` v, `cg-810f-350` v, `fx-cg50-340` v, `graph90e-340` v, `cg-810f-340` v, `fx-cg50-330` v, `graph90e-330` v, `cg-810f-330` v, `fx-cg50-320` v, `graph90e-320` v, `cg-810f-320` v | 3.80 as default; 3.70 because add-ins can crash on 3.80. | 226.6 |
| fx-CG10/20 (Prizm) (10) | - | `cg-755a-312` | `cg-755f-312` v, `cg-755a-311` v, `cg-755f-311` v, `cg-755d-310` v, `cg-755f-310` v, `cg-755d-200` v, `cg-755d-104` v, `cg-755d-103` v, `cg-755a-102` v | 93% shared content with fx-CG50 OS 3.20; on IB and NZ lists. | 107.3 |
| fx-CG100 family (9) | `fx-cg100-220` | - | `graph-math-plus-220` =, `fx-1au-graph-220` =, `fx-cg100-210` v, `graph-math-plus-210` v, `fx-1au-graph-210` v, `fx-cg100-200` v, `graph-math-plus-200` v, `fx-1au-graph-200` v | One 2.20 file for three names. | 95.4 |
| ClassPad II / fx-CP400 (7) | `classpad-02.01.7003.0000` | - | `classpad-02.01.7002.0000` v, `classpad-02.01.7001.0000` v, `classpad-02.01.6000.0000` v, `classpad-02.01.5000.0000` v, `classpad-02.01.2000.0000` v, `classpad-02.01.1000.0000` v | Approved CAS in Victoria; the Casio CAS in Germany. Newest OS only. | 138.8 |
| ClassPad 330 PLUS (2) | - | `classpad-3103` | `classpad-3102` v | Older monochrome CAS model, different hardware. | 23.5 |
| TI-30X MathPrint (3) | `ti-30x-prio-mathprint`, `ti-30x-pro-mathprint`, `ti-30x-plus-mathprint` | - | - | Three really different ROMs. Prio is on the KMK list, Plus on the NSW list. | 0.0 |
| SR-50 family (3) | `sr-50` | - | `sr-50-early` v, `sr-50a` r | SR-50 is the historic name; the 50A is a cost-reduced build. | 0.0 |
| SR-51 family (3) | - | `sr-51-ii`, `sr-51a` | `sr-51` r | 51-II is the redesign; 51A is the later of the older pair. | 0.0 |
| SR-52, SR-56 (2) | `sr-52` | `sr-56` | - | SR-52 has the card reader and introduced AOS. | 0.0 |
| TI-42 MBA, TI-55, TI-57 (3) | `ti-57` | `ti-42`, `ti-55` | - | TI-57 is the notable one. | 0.0 |
| TI-58/59 (3) | `ti-59` | `ti-58c` | `ti-58` = | TI-58 is the same file as TI-59; 58C has its own ROM. | 0.0 |
| TI Datamath (1) | `ti-datamath` | - | - | Start of TI's calculator business. | 0.0 |
| TI-73 Explorer (10) | - | `ti-73` | `ti-73-190` v, `ti-73-185` v, `ti-73-180` v, `ti-73-160` v, `ti-73-150` v, `ti-73-140` v, `ti-73-13007` v, `ti-73-13004` v, `ti-73-12017` v | On the AP list, but little else. | 4.7 |
| TI-83 Plus (11) | `ti-83-plus` | - | `ti-83-plus-se` r, `ti-83-plus-118` v, `ti-83-plus-117` v, `ti-83-plus-116` v, `ti-83-plus-115` v, `ti-83-plus-114` v, `ti-83-plus-113` v, `ti-83-plus-112` v, `ti-83-plus-110` v, `ti-83-plus-103` v | Clear demand and still accepted by AP, IB and Alberta. | 6.8 |
| TI-84 Plus (11) | `ti-84-plus` | `ti-84-plus-243` | `ti-84-plus-253mp` v, `ti-84-plus-241` v, `ti-84-plus-240` v, `ti-84-plus-230` v, `ti-84-plus-222` v, `ti-84-plus-221` v, `ti-84-plus-046` v, `ti-84-plus-001` v, `ti-84-plus-se` r | 2.55MP as default; 2.43 is the hobbyists' choice. | 10.5 |
| TI-84 Evo (1) | `ti-84-evo` | - | - | TI's 2026 flagship; on the AP list. | 0.0 |
| TI-85 (7) | - | `ti-85` | `ti-85-90` v, `ti-85-80` v, `ti-85-60` v, `ti-85-50` v, `ti-85-40` v, `ti-85-30a` v | On the AP list; the 86 covers it. | 0.8 |
| TI-86 (4) | - | `ti-86` | `ti-86-14` v, `ti-86-13` v, `ti-86-12` v | Final form of the TI-85 line. | 0.8 |
| TI-89 (8) | `ti-89` | `ti-89-105` | `ti-89-208` v, `ti-89-205200008` v, `ti-89-205200007` v, `ti-89-203` v, `ti-89-201` v, `ti-89-100` v | 2.09 as default; 1.05 for old games, no size limit. | 12.6 |
| TI-89 Titanium (3) | `ti-89-titanium` | - | `ti-89-titanium-301` v, `ti-89-titanium-300` v | Newest OS. | 8.4 |
| TI-92 Plus and Voyage 200 (12) | - | `ti-voyage-200`, `ti-92-plus` | `ti-92-plus-208` v, `ti-92-plus-205200008` v, `ti-92-plus-205200007` v, `ti-92-plus-203` v, `ti-92-plus-105` v, `ti-92-plus-100` v, `ti-voyage-200-301` v, `ti-voyage-200-209` v, `ti-voyage-200-208` v, `ti-voyage-200-207` v | Same algebra family as TI-89; large keyboard. | 29.4 |
| HP-35 (2) | `hp-35` | `hp-35-early` | - | Later ROM as default; early ROM for its famous bug. | 0.0 |
| HP-45 (2) | - | `hp-45` | `hp-45-early` v | Notable but second to HP-35. | 0.0 |
| HP Classic, others (3) | `hp-80` | `hp-55`, `hp-70` | - | HP-80 introduced time-value-of-money. | 0.0 |
| HP Woodstock (5) | `hp-25` | `hp-21`, `hp-22`, `hp-27`, `hp-29c` | - | HP-25 is the milestone of this group. | 0.0 |
| HP Spice (8) | `hp-34c` | `hp-31e`, `hp-32e`, `hp-33c`, `hp-37e`, `hp-38c` | `hp-33e` r, `hp-38e` r | HP-34C had the first Solve and integration. | 0.0 |
| HP Voyager (5) | `hp-12c`, `hp-15c`, `hp-16c` | `hp-10c`, `hp-11c` | - | 12C, 15C and 16C all have current HP products. | 0.0 |
| HP-41 (3) | `hp-41cx` | `hp-41cv` | `hp-41c` = | CX does everything. 41CV is the same file as 41C. | 0.0 |
| HP 48S/SX (8) | `hp-48sx-j` | `hp-48sx` | `hp-48s` =, `hp-48s-j` =, `hp-48sx-d` v, `hp-48sx-c` v, `hp-48sx-b` v, `hp-48sx-a` v | ROM J as default; ROM E runs old programs that J breaks. | 1.6 |
| HP 48G/G+/GX (7) | `hp-48gx` | - | `hp-48g` =, `hp-48g-plus` =, `hp-48gx-p` v, `hp-48gx-m` v, `hp-48gx-l` v, `hp-48gx-k` v | Final ROM R serves all three names. | 3.1 |
| HP 38G/39G/40G (3) | - | `hp-40g`, `hp-38g` | `hp-39g` = | School models; 39G is the same file as 40G. | 1.0 |
| HP 49G (1) | `hp-49g` | - | - | HP's first flash model, with CAS. | 0.0 |
| Sinclair Scientific (1) | `sinclair-scientific` | - | - | The only Sinclair. | 0.0 |