//! The 2,048 words of the English BIP-39 word list, sorted, packed into one text with
//! 64-word checkpoints and 4-bit `(length - 3)` nibbles.

/// Minimum byte length of an English BIP-39 word, subtracted before nibble packing.
pub(crate) const MIN_WORD_LEN: usize = 3;

/// Log2 of the word stride between entries of [`CHECKPOINTS`].
pub(crate) const CHECKPOINT_SHIFT: usize = 6;

/// Mask of a word's offset within a 64-word checkpoint block.
pub(crate) const CHECKPOINT_MASK: usize = (1 << CHECKPOINT_SHIFT) - 1;

/// The ordered first letters and the exclusive upper bound.
const LETTERS: &[u8; 27] = b"abcdefghijklmnopqrstuvwxyz{";

/// The first word index for each letter and the end of the list, derived from [`LENGTHS`] and
/// [`TEXT`].
pub(crate) static LETTER_STARTS: [u16; LETTERS.len()] = {
    let mut starts = [crate::bip39::WORD_COUNT; LETTERS.len()];
    let mut remaining_letters: &[u8] = LETTERS;
    let mut remaining_starts: &mut [u16] = &mut starts;
    let mut word: u16 = 0;
    let mut position: usize = 0;
    let mut text_offset: usize = 0;
    // Bound: each pass consumes one of the 27 letters and one start slot until either slice ends.
    while let (Some((&letter, rest_letters)), Some((start_slot, rest_starts))) =
        (remaining_letters.split_first(), remaining_starts.split_first_mut())
    {
        // Bound: each pass increments `word` by one until it reaches `WORD_COUNT` or `letter`.
        while word < crate::bip39::WORD_COUNT {
            let Some((_, [initial, ..])) = TEXT.split_at_checked(text_offset) else {
                panic!("each word offset points inside its text");
            };
            assert!(
                initial.is_ascii_lowercase(),
                "each English word begins with a lowercase letter"
            );
            if *initial >= letter {
                break;
            }
            let Some((_, [packed, ..])) = LENGTHS.split_at_checked(position >> 1_u32) else {
                panic!("each word index has a packed length nibble");
            };
            let nibble = if (position & 1) == 0 { *packed & 0x0F } else { *packed >> 4_u32 };
            let word_len = crate::cast::widen_u32_to_usize(u32::from_le_bytes([nibble, 0, 0, 0]))
                + MIN_WORD_LEN;
            text_offset += word_len;
            position += 1;
            word = word.saturating_add(1);
        }
        *start_slot = word;
        remaining_letters = rest_letters;
        remaining_starts = rest_starts;
    }
    assert!(text_offset == TEXT.len(), "packed word lengths sum to the exact text length");
    starts
};

/// The words, one after another without separators.
pub(crate) static TEXT: &[u8; 11068] = b"\
abandonabilityableaboutaboveabsentabsorbabstractabsurdabuseaccessaccidentaccountaccuseachieveaci\
dacousticacquireacrossactactionactoractressactualadaptaddaddictaddressadjustadmitadultadvanceadv\
iceaerobicaffairaffordafraidagainageagentagreeaheadaimairairportaislealarmalbumalcoholalertalien\
allalleyallowalmostalonealphaalreadyalsoalteralwaysamateuramazingamongamountamusedanalystanchora\
ncientangerangleangryanimalankleannounceannualanotheranswerantennaantiqueanxietyanyapartapologya\
ppearappleapproveaprilarcharcticareaarenaarguearmarmedarmorarmyaroundarrangearrestarrivearrowart\
artefactartistartworkaskaspectassaultassetassistassumeasthmaathleteatomattackattendattitudeattra\
ctauctionauditaugustauntauthorautoautumnaverageavocadoavoidawakeawareawayawesomeawfulawkwardaxis\
babybachelorbaconbadgebagbalancebalconyballbamboobananabannerbarbarelybargainbarrelbasebasicbask\
etbattlebeachbeanbeautybecausebecomebeefbeforebeginbehavebehindbelievebelowbeltbenchbenefitbestb\
etraybetterbetweenbeyondbicyclebidbikebindbiologybirdbirthbitterblackbladeblameblanketblastbleak\
blessblindbloodblossomblouseblueblurblushboardboatbodyboilbombbonebonusbookboostborderboringborr\
owbossbottombounceboxboybracketbrainbrandbrassbravebreadbreezebrickbridgebriefbrightbringbriskbr\
occolibrokenbronzebroombrotherbrownbrushbubblebuddybudgetbuffalobuildbulbbulkbulletbundlebunkerb\
urdenburgerburstbusbusinessbusybutterbuyerbuzzcabbagecabincablecactuscagecakecallcalmcameracampc\
ancanalcancelcandycannoncanoecanvascanyoncapablecapitalcaptaincarcarboncardcargocarpetcarrycartc\
asecashcasinocastlecasualcatcatalogcatchcategorycattlecaughtcausecautioncaveceilingcelerycementc\
ensuscenturycerealcertainchairchalkchampionchangechaoschapterchargechasechatcheapcheckcheesechef\
cherrychestchickenchiefchildchimneychoicechoosechronicchucklechunkchurncigarcinnamoncirclecitize\
ncitycivilclaimclapclarifyclawclaycleanclerkcleverclickclientcliffclimbclinicclipclockclogclosec\
lothcloudclownclubclumpclusterclutchcoachcoastcoconutcodecoffeecoilcoincollectcolorcolumncombine\
comecomfortcomiccommoncompanyconcertconductconfirmcongressconnectconsidercontrolconvincecookcool\
coppercopycoralcorecorncorrectcostcottoncouchcountrycouplecoursecousincovercoyotecrackcradlecraf\
tcramcranecrashcratercrawlcrazycreamcreditcreekcrewcricketcrimecrispcriticcropcrosscrouchcrowdcr\
ucialcruelcruisecrumblecrunchcrushcrycrystalcubeculturecupcupboardcuriouscurrentcurtaincurvecush\
ioncustomcutecycledaddamagedampdancedangerdaringdashdaughterdawndaydealdebatedebrisdecadedecembe\
rdecidedeclinedecoratedecreasedeerdefensedefinedefydegreedelaydeliverdemanddemisedenialdentistde\
nydepartdependdepositdepthdeputyderivedescribedesertdesigndeskdespairdestroydetaildetectdevelopd\
evicedevotediagramdialdiamonddiarydicedieseldietdifferdigitaldignitydilemmadinnerdinosaurdirectd\
irtdisagreediscoverdiseasedishdismissdisorderdisplaydistancedivertdividedivorcedizzydoctordocume\
ntdogdolldolphindomaindonatedonkeydonordoordosedoubledovedraftdragondramadrasticdrawdreamdressdr\
iftdrilldrinkdripdrivedropdrumdryduckdumbduneduringdustdutchdutydwarfdynamiceagereagleearlyearne\
artheasilyeasteasyechoecologyeconomyedgeediteducateefforteggeighteitherelbowelderelectricelegant\
elementelephantelevatoreliteelseembarkembodyembraceemergeemotionemployempoweremptyenableenactend\
endlessendorseenemyenergyenforceengageengineenhanceenjoyenlistenoughenrichenrollensureenterentir\
eentryenvelopeepisodeequalequiperaeraseerodeerosionerroreruptescapeessayessenceestateeternalethi\
csevidenceevilevokeevolveexactexampleexcessexchangeexciteexcludeexcuseexecuteexerciseexhaustexhi\
bitexileexistexitexoticexpandexpectexpireexplainexposeexpressextendextraeyeeyebrowfabricfacefacu\
ltyfadefaintfaithfallfalsefamefamilyfamousfanfancyfantasyfarmfashionfatfatalfatherfatiguefaultfa\
voritefeaturefebruaryfederalfeefeedfeelfemalefencefestivalfetchfeverfewfiberfictionfieldfigurefi\
lefilmfilterfinalfindfinefingerfinishfirefirmfirstfiscalfishfitfitnessfixflagflameflashflatflavo\
rfleeflightflipfloatflockfloorflowerfluidflushflyfoamfocusfogfoilfoldfollowfoodfootforceforestfo\
rgetforkfortuneforumforwardfossilfosterfoundfoxfragileframefrequentfreshfriendfringefrogfrontfro\
stfrownfrozenfruitfuelfunfunnyfurnacefuryfuturegadgetgaingalaxygallerygamegapgaragegarbagegarden\
garlicgarmentgasgaspgategathergaugegazegeneralgeniusgenregentlegenuinegestureghostgiantgiftgiggl\
egingergiraffegirlgivegladglanceglareglassglideglimpseglobegloomglorygloveglowgluegoatgoddessgol\
dgoodgoosegorillagospelgossipgoverngowngrabgracegraingrantgrapegrassgravitygreatgreengridgriefgr\
itgrocerygroupgrowgruntguardguessguideguiltguitargungymhabithairhalfhammerhamsterhandhappyharbor\
hardharshharvesthathavehawkhazardheadhealthheartheavyhedgehogheighthellohelmethelphenherohiddenh\
ighhillhinthiphirehistoryhobbyhockeyholdholeholidayhollowhomehoneyhoodhopehornhorrorhorsehospita\
lhosthotelhourhoverhubhugehumanhumblehumorhundredhungryhunthurdlehurryhurthusbandhybridiceiconid\
eaidentifyidleignoreillillegalillnessimageimitateimmenseimmuneimpactimposeimproveimpulseinchincl\
udeincomeincreaseindexindicateindoorindustryinfantinflictinforminhaleinheritinitialinjectinjuryi\
nmateinnerinnocentinputinquiryinsaneinsectinsideinspireinstallintactinterestintoinvestinviteinvo\
lveironislandisolateissueitemivoryjacketjaguarjarjazzjealousjeansjellyjeweljobjoinjokejourneyjoy\
judgejuicejumpjunglejuniorjunkjustkangarookeenkeepketchupkeykickkidkidneykindkingdomkisskitkitch\
enkitekittenkiwikneeknifeknockknowlablabellaborladderladylakelamplanguagelaptoplargelaterlatinla\
ughlaundrylavalawlawnlawsuitlayerlazyleaderleaflearnleavelectureleftleglegallegendleisurelemonle\
ndlengthlensleopardlessonletterlevelliarlibertylibrarylicenselifeliftlightlikelimblimitlinklionl\
iquidlistlittlelivelizardloadloanlobsterlocallocklogiclonelylonglooplotteryloudloungeloveloyallu\
ckyluggagelumberlunarlunchluxurylyricsmachinemadmagicmagnetmaidmailmainmajormakemammalmanmanagem\
andatemangomansionmanualmaplemarblemarchmarginmarinemarketmarriagemaskmassmastermatchmaterialmat\
hmatrixmattermaximummazemeadowmeanmeasuremeatmechanicmedalmediamelodymeltmembermemorymentionmenu\
mercymergemeritmerrymeshmessagemetalmethodmiddlemidnightmilkmillionmimicmindminimumminorminutemi\
raclemirrormiserymissmistakemixmixedmixturemobilemodelmodifymommomentmonitormonkeymonstermonthmo\
onmoralmoremorningmosquitomothermotionmotormountainmousemovemoviemuchmuffinmulemultiplymusclemus\
eummushroommusicmustmutualmyselfmysterymythnaivenamenapkinnarrownastynationnaturenearneckneedneg\
ativeneglectneithernephewnervenestnetnetworkneutralnevernewsnextnicenightnoblenoisenomineenoodle\
normalnorthnosenotablenotenothingnoticenovelnownuclearnumbernursenutoakobeyobjectobligeobscureob\
serveobtainobviousoccuroceanoctoberodoroffofferofficeoftenoilokayoldoliveolympicomitonceoneonion\
onlineonlyopenoperaopinionopposeoptionorangeorbitorchardorderordinaryorganorientoriginalorphanos\
trichotheroutdoorouteroutputoutsideovalovenoverownowneroxygenoysterozonepactpaddlepagepairpalace\
palmpandapanelpanicpantherpaperparadeparentparkparrotpartypasspatchpathpatientpatrolpatternpause\
pavepaymentpeacepeanutpearpeasantpelicanpenpenaltypencilpeoplepepperperfectpermitpersonpetphonep\
hotophrasephysicalpianopicnicpicturepiecepigpigeonpillpilotpinkpioneerpipepistolpitchpizzaplacep\
lanetplasticplateplaypleasepledgepluckplugplungepoempoetpointpolarpolepolicepondponypoolpopularp\
ortionpositionpossiblepostpotatopotterypovertypowderpowerpracticepraisepredictpreferprepareprese\
ntprettypreventpriceprideprimaryprintpriorityprisonprivateprizeproblemprocessproduceprofitprogra\
mprojectpromoteproofpropertyprosperprotectproudprovidepublicpuddingpullpulppulsepumpkinpunchpupi\
lpuppypurchasepuritypurposepursepushputpuzzlepyramidqualityquantumquarterquestionquickquitquizqu\
oterabbitraccoonracerackradarradiorailrainraiserallyrampranchrandomrangerapidrarerateratherraven\
rawrazorreadyrealreasonrebelrebuildrecallreceivereciperecordrecyclereducereflectreformrefuseregi\
onregretregularrejectrelaxreleasereliefrelyremainrememberremindremoverenderrenewrentreopenrepair\
repeatreplacereportrequirerescueresembleresistresourceresponseresultretireretreatreturnreunionre\
vealreviewrewardrhythmribribbonricerichrideridgeriflerightrigidringriotrippleriskritualrivalrive\
rroadroastrobotrobustrocketromanceroofrookieroomroserotateroughroundrouteroyalrubberruderugruler\
unrunwayruralsadsaddlesadnesssafesailsaladsalmonsalonsaltsalutesamesamplesandsatisfysatoshisauce\
sausagesavesayscalescanscarescattersceneschemeschoolsciencescissorsscorpionscoutscrapscreenscrip\
tscrubseasearchseasonseatsecondsecretsectionsecurityseedseeksegmentselectsellseminarseniorsenses\
entenceseriesservicesessionsettlesetupsevenshadowshaftshallowshareshedshellsheriffshieldshiftshi\
neshipshivershockshoeshootshopshortshouldershoveshrimpshrugshuffleshysiblingsicksidesiegesightsi\
gnsilentsilksillysilversimilarsimplesincesingsirensistersituatesixsizeskatesketchskiskillskinski\
rtskullslabslamsleepslendersliceslideslightslimsloganslotslowslushsmallsmartsmilesmokesmoothsnac\
ksnakesnapsniffsnowsoapsoccersocialsocksodasoftsolarsoldiersolidsolutionsolvesomeonesongsoonsorr\
ysortsoulsoundsoupsourcesouthspacesparespatialspawnspeakspecialspeedspellspendspherespicespiders\
pikespinspiritsplitspoilsponsorspoonsportspotsprayspreadspringspysquaresqueezesquirrelstablestad\
iumstaffstagestairsstampstandstartstatestaysteaksteelstemstepstereostickstillstingstockstomachst\
onestoolstorystovestrategystreetstrikestrongstrugglestudentstuffstumblestylesubjectsubmitsubways\
uccesssuchsuddensuffersugarsuggestsuitsummersunsunnysunsetsupersupplysupremesuresurfacesurgesurp\
risesurroundsurveysuspectsustainswallowswampswapswarmswearsweetswiftswimswingswitchswordsymbolsy\
mptomsyrupsystemtabletackletagtailtalenttalktanktapetargettasktastetattootaxiteachteamtelltenten\
anttennistenttermtesttextthankthatthemethentheorytheretheythingthisthoughtthreethrivethrowthumbt\
hundertickettidetigertilttimbertimetinytiptiredtissuetitletoasttobaccotodaytoddlertoetogethertoi\
lettokentomatotomorrowtonetonguetonighttooltoothtoptopictoppletorchtornadotortoisetosstotaltouri\
sttowardtowertowntoytracktradetraffictragictraintransfertraptrashtraveltraytreattreetrendtrialtr\
ibetricktriggertrimtriptrophytroubletrucktruetrulytrumpettrusttruthtrytubetuitiontumbletunatunne\
lturkeyturnturtletwelvetwentytwicetwintwisttwotypetypicaluglyumbrellaunableunawareuncleuncoverun\
derundounfairunfoldunhappyuniformuniqueunituniverseunknownunlockuntilunusualunveilupdateupgradeu\
pholduponupperupseturbanurgeusageuseusedusefuluselessusualutilityvacantvacuumvaguevalidvalleyval\
vevanvanishvaporvariousvastvaultvehiclevelvetvendorventurevenueverbverifyversionveryvesselvetera\
nviablevibrantviciousvictoryvideoviewvillagevintageviolinvirtualvirusvisavisitvisualvitalvividvo\
calvoicevoidvolcanovolumevotevoyagewagewagonwaitwalkwallwalnutwantwarfarewarmwarriorwashwaspwast\
ewaterwavewaywealthweaponwearweaselweatherwebweddingweekendweirdwelcomewestwetwhalewhatwheatwhee\
lwhenwherewhipwhisperwidewidthwifewildwillwinwindowwinewingwinkwinnerwinterwirewisdomwisewishwit\
nesswolfwomanwonderwoodwoolwordworkworldworryworthwrapwreckwrestlewristwritewrongyardyearyellowy\
ouyoungyouthzebrazerozonezoo\
";

/// Byte offset in [`TEXT`] of every 64th word, followed by [`TEXT`]'s length.
#[rustfmt::skip]
pub(crate) static CHECKPOINTS: [u16; 33] = [
    0, 358, 726, 1071, 1407, 1756, 2118, 2464, 2856, 3191, 3569, 3910, 4237, 4564, 4881, 5259,
    5570, 5902, 6258, 6603, 6943, 7284, 7678, 8042, 8366, 8724, 9042, 9395, 9730, 10068, 10414,
    10762, 11068,
];

/// Packed 4-bit `(word_len - 3)` nibbles for all 2,048 words: even word in the low nibble, odd
/// word in the high nibble.
#[rustfmt::skip]
pub(crate) static LENGTHS: [u8; 1024] = [
    0x44, 0x21, 0x32, 0x53, 0x23, 0x53, 0x34, 0x14, 0x45, 0x03, 0x23, 0x34, 0x02, 0x43, 0x23, 0x42,
    0x43, 0x33, 0x23, 0x20, 0x22, 0x00, 0x24, 0x22, 0x24, 0x02, 0x22, 0x23, 0x42, 0x21, 0x43, 0x24,
    0x33, 0x34, 0x24, 0x22, 0x23, 0x35, 0x34, 0x44, 0x04, 0x42, 0x23, 0x24, 0x31, 0x21, 0x02, 0x22,
    0x31, 0x34, 0x23, 0x50, 0x43, 0x30, 0x24, 0x33, 0x43, 0x31, 0x53, 0x44, 0x32, 0x31, 0x31, 0x44,
    0x22, 0x12, 0x24, 0x14, 0x51, 0x22, 0x40, 0x14, 0x33, 0x03, 0x43, 0x13, 0x32, 0x23, 0x31, 0x34,
    0x31, 0x32, 0x43, 0x12, 0x42, 0x31, 0x43, 0x43, 0x10, 0x41, 0x21, 0x23, 0x22, 0x24, 0x22, 0x22,
    0x34, 0x11, 0x22, 0x11, 0x11, 0x21, 0x21, 0x33, 0x13, 0x33, 0x00, 0x24, 0x22, 0x22, 0x23, 0x23,
    0x23, 0x52, 0x33, 0x42, 0x22, 0x23, 0x43, 0x12, 0x31, 0x33, 0x33, 0x02, 0x15, 0x23, 0x41, 0x22,
    0x13, 0x11, 0x31, 0x01, 0x32, 0x32, 0x32, 0x43, 0x44, 0x30, 0x21, 0x23, 0x11, 0x31, 0x33, 0x40,
    0x52, 0x33, 0x42, 0x41, 0x33, 0x43, 0x43, 0x22, 0x35, 0x42, 0x23, 0x21, 0x32, 0x31, 0x42, 0x22,
    0x34, 0x43, 0x24, 0x22, 0x35, 0x14, 0x22, 0x41, 0x11, 0x22, 0x23, 0x23, 0x32, 0x21, 0x21, 0x22,
    0x12, 0x42, 0x23, 0x42, 0x31, 0x11, 0x24, 0x43, 0x41, 0x32, 0x44, 0x44, 0x45, 0x45, 0x15, 0x31,
    0x21, 0x11, 0x14, 0x23, 0x34, 0x33, 0x32, 0x32, 0x12, 0x22, 0x23, 0x22, 0x23, 0x41, 0x22, 0x13,
    0x32, 0x42, 0x32, 0x34, 0x02, 0x14, 0x04, 0x45, 0x44, 0x42, 0x13, 0x02, 0x13, 0x32, 0x13, 0x15,
    0x10, 0x33, 0x53, 0x43, 0x55, 0x41, 0x13, 0x23, 0x34, 0x33, 0x14, 0x33, 0x24, 0x33, 0x35, 0x13,
    0x44, 0x33, 0x34, 0x43, 0x41, 0x12, 0x13, 0x43, 0x44, 0x53, 0x13, 0x55, 0x14, 0x54, 0x54, 0x33,
    0x24, 0x53, 0x10, 0x34, 0x33, 0x12, 0x31, 0x21, 0x23, 0x14, 0x22, 0x22, 0x12, 0x12, 0x01, 0x11,
    0x31, 0x21, 0x21, 0x24, 0x22, 0x21, 0x13, 0x11, 0x44, 0x11, 0x34, 0x20, 0x23, 0x52, 0x44, 0x55,
    0x12, 0x33, 0x34, 0x34, 0x24, 0x23, 0x40, 0x24, 0x43, 0x33, 0x24, 0x33, 0x33, 0x23, 0x23, 0x45,
    0x22, 0x20, 0x42, 0x22, 0x23, 0x34, 0x34, 0x15, 0x32, 0x42, 0x53, 0x43, 0x43, 0x45, 0x24, 0x12,
    0x33, 0x33, 0x34, 0x34, 0x02, 0x34, 0x41, 0x21, 0x12, 0x12, 0x33, 0x20, 0x14, 0x04, 0x32, 0x24,
    0x45, 0x45, 0x10, 0x31, 0x52, 0x22, 0x20, 0x24, 0x13, 0x31, 0x12, 0x31, 0x13, 0x21, 0x13, 0x40,
    0x10, 0x22, 0x31, 0x31, 0x21, 0x22, 0x23, 0x02, 0x21, 0x10, 0x31, 0x11, 0x32, 0x13, 0x24, 0x34,
    0x23, 0x40, 0x52, 0x32, 0x13, 0x22, 0x32, 0x12, 0x20, 0x14, 0x33, 0x31, 0x14, 0x30, 0x34, 0x43,
    0x10, 0x31, 0x12, 0x34, 0x32, 0x44, 0x22, 0x31, 0x43, 0x11, 0x31, 0x22, 0x42, 0x22, 0x22, 0x11,
    0x41, 0x11, 0x42, 0x33, 0x13, 0x21, 0x22, 0x22, 0x24, 0x12, 0x12, 0x24, 0x21, 0x22, 0x22, 0x03,
    0x20, 0x11, 0x43, 0x21, 0x13, 0x42, 0x10, 0x31, 0x31, 0x22, 0x35, 0x32, 0x01, 0x31, 0x11, 0x01,
    0x41, 0x32, 0x11, 0x34, 0x21, 0x11, 0x31, 0x52, 0x21, 0x21, 0x10, 0x32, 0x42, 0x13, 0x23, 0x41,
    0x03, 0x11, 0x15, 0x03, 0x44, 0x42, 0x34, 0x33, 0x44, 0x41, 0x53, 0x52, 0x53, 0x43, 0x33, 0x44,
    0x33, 0x23, 0x25, 0x34, 0x33, 0x44, 0x53, 0x31, 0x43, 0x31, 0x24, 0x21, 0x33, 0x10, 0x24, 0x22,
    0x10, 0x41, 0x20, 0x12, 0x33, 0x11, 0x15, 0x41, 0x10, 0x30, 0x41, 0x01, 0x14, 0x13, 0x21, 0x12,
    0x20, 0x32, 0x11, 0x51, 0x23, 0x22, 0x42, 0x01, 0x41, 0x12, 0x13, 0x22, 0x14, 0x20, 0x43, 0x12,
    0x13, 0x34, 0x23, 0x41, 0x44, 0x11, 0x12, 0x21, 0x11, 0x13, 0x13, 0x13, 0x41, 0x12, 0x32, 0x11,
    0x14, 0x13, 0x22, 0x34, 0x22, 0x33, 0x04, 0x32, 0x11, 0x21, 0x31, 0x30, 0x24, 0x34, 0x32, 0x32,
    0x33, 0x15, 0x31, 0x52, 0x31, 0x43, 0x31, 0x41, 0x51, 0x22, 0x13, 0x33, 0x14, 0x22, 0x22, 0x41,
    0x32, 0x53, 0x41, 0x12, 0x24, 0x43, 0x33, 0x41, 0x20, 0x34, 0x32, 0x30, 0x34, 0x24, 0x21, 0x41,
    0x35, 0x23, 0x25, 0x21, 0x31, 0x51, 0x33, 0x25, 0x31, 0x43, 0x21, 0x31, 0x23, 0x33, 0x11, 0x51,
    0x44, 0x23, 0x01, 0x44, 0x12, 0x11, 0x22, 0x42, 0x33, 0x12, 0x14, 0x34, 0x02, 0x34, 0x02, 0x10,
    0x33, 0x44, 0x43, 0x22, 0x14, 0x20, 0x23, 0x10, 0x20, 0x14, 0x01, 0x32, 0x11, 0x42, 0x33, 0x23,
    0x24, 0x25, 0x53, 0x43, 0x42, 0x32, 0x14, 0x11, 0x20, 0x33, 0x12, 0x13, 0x31, 0x21, 0x22, 0x24,
    0x33, 0x31, 0x12, 0x12, 0x34, 0x24, 0x41, 0x32, 0x41, 0x04, 0x34, 0x33, 0x34, 0x03, 0x22, 0x53,
    0x32, 0x24, 0x30, 0x21, 0x41, 0x31, 0x22, 0x32, 0x24, 0x31, 0x23, 0x31, 0x11, 0x22, 0x31, 0x11,
    0x41, 0x54, 0x15, 0x43, 0x34, 0x52, 0x43, 0x43, 0x34, 0x24, 0x42, 0x52, 0x43, 0x42, 0x44, 0x43,
    0x44, 0x52, 0x44, 0x42, 0x43, 0x11, 0x42, 0x22, 0x52, 0x43, 0x12, 0x30, 0x44, 0x44, 0x25, 0x11,
    0x32, 0x14, 0x21, 0x12, 0x21, 0x12, 0x32, 0x22, 0x11, 0x23, 0x20, 0x12, 0x23, 0x34, 0x34, 0x43,
    0x43, 0x33, 0x33, 0x34, 0x42, 0x13, 0x53, 0x33, 0x23, 0x31, 0x33, 0x34, 0x34, 0x35, 0x55, 0x33,
    0x34, 0x34, 0x33, 0x03, 0x13, 0x11, 0x22, 0x22, 0x11, 0x13, 0x23, 0x12, 0x22, 0x33, 0x14, 0x13,
    0x31, 0x22, 0x22, 0x13, 0x10, 0x30, 0x02, 0x43, 0x11, 0x32, 0x12, 0x13, 0x13, 0x44, 0x42, 0x01,
    0x12, 0x42, 0x32, 0x43, 0x55, 0x22, 0x33, 0x02, 0x33, 0x31, 0x43, 0x15, 0x41, 0x13, 0x34, 0x52,
    0x43, 0x34, 0x22, 0x23, 0x24, 0x21, 0x34, 0x22, 0x31, 0x12, 0x12, 0x52, 0x32, 0x42, 0x40, 0x11,
    0x22, 0x31, 0x21, 0x43, 0x23, 0x21, 0x43, 0x10, 0x32, 0x20, 0x21, 0x12, 0x21, 0x24, 0x32, 0x31,
    0x11, 0x22, 0x22, 0x32, 0x22, 0x21, 0x11, 0x33, 0x11, 0x21, 0x24, 0x25, 0x14, 0x21, 0x11, 0x12,
    0x23, 0x22, 0x24, 0x42, 0x22, 0x32, 0x32, 0x12, 0x23, 0x42, 0x22, 0x21, 0x33, 0x30, 0x54, 0x43,
    0x22, 0x23, 0x22, 0x12, 0x22, 0x11, 0x23, 0x22, 0x42, 0x22, 0x22, 0x35, 0x33, 0x45, 0x42, 0x42,
    0x33, 0x14, 0x33, 0x42, 0x31, 0x20, 0x23, 0x43, 0x41, 0x52, 0x35, 0x44, 0x24, 0x21, 0x22, 0x12,
    0x32, 0x32, 0x24, 0x23, 0x03, 0x31, 0x11, 0x31, 0x21, 0x13, 0x12, 0x01, 0x33, 0x11, 0x11, 0x12,
    0x12, 0x23, 0x21, 0x41, 0x32, 0x22, 0x34, 0x21, 0x31, 0x11, 0x20, 0x23, 0x42, 0x42, 0x50, 0x23,
    0x53, 0x31, 0x14, 0x02, 0x32, 0x42, 0x15, 0x42, 0x23, 0x01, 0x22, 0x34, 0x52, 0x21, 0x13, 0x12,
    0x22, 0x22, 0x14, 0x31, 0x24, 0x21, 0x24, 0x02, 0x41, 0x13, 0x33, 0x31, 0x33, 0x12, 0x02, 0x41,
    0x51, 0x43, 0x42, 0x12, 0x33, 0x44, 0x13, 0x45, 0x23, 0x34, 0x43, 0x13, 0x22, 0x12, 0x02, 0x31,
    0x24, 0x34, 0x23, 0x32, 0x02, 0x23, 0x14, 0x42, 0x33, 0x24, 0x31, 0x14, 0x43, 0x43, 0x44, 0x12,
    0x44, 0x43, 0x12, 0x32, 0x22, 0x22, 0x41, 0x13, 0x13, 0x12, 0x11, 0x13, 0x14, 0x14, 0x21, 0x12,
    0x30, 0x13, 0x43, 0x40, 0x24, 0x14, 0x20, 0x21, 0x12, 0x12, 0x14, 0x12, 0x11, 0x30, 0x11, 0x31,
    0x13, 0x13, 0x41, 0x21, 0x13, 0x11, 0x21, 0x22, 0x21, 0x24, 0x22, 0x11, 0x03, 0x22, 0x12, 0x01,
];
