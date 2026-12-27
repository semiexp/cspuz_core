use crate::board::Board;

macro_rules! dispatch_enumerate {
    ( $mod:ident, $aliases:expr, $puzzle_kind:expr, $url:expr, $num_max_answers:expr ) => {};
    ( $mod:ident, $aliases:expr, $puzzle_kind:expr, $url:expr, $num_max_answers:expr, $enumerate:ident ) => {
        for alias in $aliases {
            if $puzzle_kind == alias {
                return Some(super::$mod::enumerate($url, $num_max_answers));
            }
        }
    };
}

macro_rules! dispatch_enumerate_list {
    ( $ret:expr, $en_name:expr, $ja_name:expr ) => {};
    ( $ret:expr, $en_name:expr, $ja_name:expr, $enumerable:ident) => {
        $ret.push((String::from($en_name), String::from($ja_name)));
    };
}

macro_rules! puzzle_list {
    ( $mod_name:ident, $( ($mod:ident, $aliases: expr, $en_name:expr, $ja_name:expr $(, $enumerable:ident )? ) ),* $(,)? ) => {
        $(
            pub mod $mod;
        )*

        mod $mod_name {
            pub fn dispatch(puzzle_kind: &str, url: &str) -> Option<Result<super::Board, &'static str>> {
                $(
                    for alias in $aliases {
                        if puzzle_kind == alias {
                            return Some(super::$mod::solve(url));
                        }
                    }
                )*

                None
            }

            #[allow(unused)]
            pub fn dispatch_enumerate(
                #[allow(unused)]
                puzzle_kind: &str,
                #[allow(unused)]
                url: &str,
                #[allow(unused)]
                num_max_answers: usize,
            ) -> Option<Result<(super::Board, Vec<super::Board>), &'static str>> {
                $(
                    dispatch_enumerate!($mod, $aliases, puzzle_kind, url, num_max_answers $(, $enumerable)?);
                )*

                None
            }

            pub fn list_puzzles() -> Vec<(String, String)> {
                vec![
                    $(
                        (String::from($en_name), String::from($ja_name)),
                    )*
                ]
            }

            #[allow(unused)]
            pub fn list_puzzles_with_key() -> Vec<(String, String, String)> {
                vec![
                    $(
                        (String::from($aliases[0]), String::from($en_name), String::from($ja_name)),
                    )*
                ]
            }

            #[allow(unused)]
            pub fn list_puzzles_enumerate() -> Vec<(String, String)> {
                let mut ret = vec![];
                $(
                    dispatch_enumerate_list!(ret, $en_name, $ja_name $(, $enumerable)?);
                )*
                ret
            }
        }
    };
}

macro_rules! dispatch_pzpr_aliases_for_kudamono {
    ( $mod:ident, $aliases:expr, $puzzle_kind:expr, $url:expr ) => {};
    ( $mod:ident, $aliases:expr, $puzzle_kind:expr, $url:expr, $pzpr_aliases:expr ) => {
        for alias in $pzpr_aliases {
            if $puzzle_kind == alias {
                return Some(super::$mod::solve($url));
            }
        }
    };
}

macro_rules! kudamono_puzzle_list {
    ( $mod_name:ident, $( ($mod:ident, $aliases: expr, $en_name:expr, $ja_name:expr $(, $pzpr_aliases: expr )? ) ),* $(,)? ) => {
        $(
            pub mod $mod;
        )*

        mod $mod_name {
            pub fn dispatch_kudamono(puzzle_kind: &str, url: &str) -> Option<Result<super::Board, &'static str>> {
                $(
                    for alias in $aliases {
                        if puzzle_kind == alias {
                            return Some(super::$mod::solve(url));
                        }
                    }
                )*

                None
            }

            pub fn dispatch_pzpr(puzzle_kind: &str, url: &str) -> Option<Result<super::Board, &'static str>> {
                $(
                    dispatch_pzpr_aliases_for_kudamono!($mod, $aliases, puzzle_kind, url $(, $pzpr_aliases)?);
                )*

                None
            }

            pub fn list_puzzles() -> Vec<(String, String)> {
                vec![
                    $(
                        (String::from($en_name), String::from($ja_name)),
                    )*
                ]
            }

            #[allow(unused)]
            pub fn list_puzzles_with_key() -> Vec<(String, String, String)> {
                vec![
                    $(
                        (String::from($aliases[0]), String::from($en_name), String::from($ja_name)),
                    )*
                ]
            }
        }
    };
}

pub mod heyawake_internal;

#[rustfmt::skip]
puzzle_list!(puzz_link,
    (akari, ["akari"], "Akari", "美術館"),
    (akichiwake, ["akichi"], "Akichiwake", "Akichiwake"),
    (aqre, ["aqre"], "Aqre", "Aqre"),
    (aquapelago, ["aquapelago"], "Aquapelago", "Aquapelago"),
    (aquarium, ["aquarium"], "Aquarium", "アクアプレース"),
    (araf, ["araf"], "Araf", "相ダ部屋"),
    (archipelago, ["archipelago"], "Archipelago", "Archipelago"),
    (armyants, ["armyants"], "Army Ants", "ぐんたいあり"),
    (ayeheya, ["ayeheya"], "Ekawayeh (Symmetry Heyawake)", "∀人∃ＨＥＹＡ"),
    (balloon, ["balloon"], "Balloon Box (Revised)", "風船箱 (改訂版)"),
    (balance_loop, ["balance"], "Balance Loop", "Balance Loop"),
    (barns, ["barns"], "Barns", "バーンズ"),
    (battleship, ["battleship"], "Battleship", "Battleship"),
    (bdwalk, ["bdwalk"], "Building Walk", "ビルウォーク"),
    (bosanowa, ["bosanowa"], "Bosanowa", "ボサノワ"),
    (bramble, ["bramble"], "Bramble", "Bramble"),
    (canalview, ["canal"], "Canal View", "Canal View"),
    (castle_wall, ["castle"], "Castle Wall", "Castle Wall"),
    (cave, ["cave"], "Cave", "バッグ"),
    (chainedb, ["chainedb"], "Chained Block", "チェンブロ"),
    (chocobanana, ["cbanana"], "Choco Banana", "チョコバナナ"),
    (chocona, ["chocona"], "Chocona", "チョコナ"),
    (circlesquare, ["circlesquare"], "Circles and Squares", "Circles and Squares"),
    (city_space, ["cityspace"], "City Space", "City Space"),
    (cocktail, ["cocktail"], "Cocktail Lamp", "カクテルランプ"),
    (coffeemilk, ["coffeemilk"], "Coffee Milk", "コーヒー牛乳"),
    (compass, ["compass"], "Compass", "Compass"),
    (context, ["context"], "Context", "Context"),
    (coral, ["coral"], "Coral", "Coral"),
    (country_road, ["country"], "Country Road", "カントリーロード"),
    (creek, ["creek"], "Creek", "クリーク"),
    (cross_the_streams, ["cts"], "Cross the Streams", "Cross the Streams"),
    (curvedata, ["curvedata"], "Curve Data", "カーブデータ", enumerable),
    (dbchoco, ["dbchoco"], "Double Choco", "ダブルチョコ"),
    (detour, ["detour"], "Detour", "Detour"),
    (disco, ["disco"], "Disconnection", "ディスコネクション"),
    (dominion, ["dominion"], "Dominion", "ドミニオン"),
    (doppelblock, ["doppelblock"], "Doppelblock", "ビトゥイーン・サム"),
    (dotchi, ["dotchi"], "Dotchi-Loop", "ドッチループ"),
    (dotchi2, ["dotchi2"], "Dotchi Dotchi Loop", "ドッチドッチループ"),
    (doubleback, ["doubleback"], "Double Back", "Double Back"),
    (easyasabc, ["easyasabc"], "Easy as ABC", "ABCプレース"),
    (energywalk, ["energywalk"], "Energy Walk", "Energy Walk"),
    (evolmino, ["evolmino"], "Evolmino", "シンカミノ"),
    (fillmat, ["fillmat"], "Fillmat", "フィルマット"),
    (fillomino, ["fillomino"], "Fillomino", "フィルオミノ"),
    (firefly, ["firefly"], "Firefly", "ホタルビーム"),
    (firewalk, ["firewalk"], "Firewalk", "ファイアウォーク"),
    (fivecells, ["fivecells"], "Fivecells", "ファイブセルズ"),
    (forestwalk, ["forestwalk"], "Forest Walk", "フォレストウォーク"),
    (fourcells, ["fourcells"], "Fourcells", "フォーセルズ"),
    (geradeweg, ["geradeweg"], "Geradeweg", "グラーデヴェグ"),
    (gokigen, ["gokigen"], "Slant", "ごきげんななめ"),
    (gravel, ["gravel"], "Gravel", "Gravel"),
    (guidearrow, ["guidearrow"], "Guide Arrow", "ガイドアロー"),
    (hashi, ["hashi"], "Hashiwokakero", "橋をかけろ"),
    (hebiichigo, ["hebi"], "Hebi-Ichigo", "へびいちご"),
    (herugolf, ["herugolf"], "Herugolf", "ヘルゴルフ"),
    (heteromino, ["heteromino"], "Heteromino", "ヘテロミノ"),
    (heyajirimisaki, ["heyajirimisaki"], "Heyajirimisaki", "へやジリみさき"),
    (heyawake, ["heyawake"], "Heyawake", "へやわけ", enumerable),
    (hitori, ["hitori"], "Hitori", "ひとりにしてくれ"),
    (icewalk, ["icewalk"], "Ice Walk", "アイスウォーク"),
    (ichimaga, ["ichimaga"], "Ichimaga", "イチマガ"),
    (inverse_litso, ["invlitso"], "Inverse LITSO", "Inverse LITSO"),
    (isowatari, ["isowatari"], "Isowatari", "イソワタリ"),
    (japanese_sums, ["japanesesums"], "Japanese Sums", "Japanese Sums"),
    (jatahoku, ["jatahoku"], "JaTaHoku", "JaTaHoku"),
    (juosan, ["juosan"], "Juosan", "縦横さん"),
    (kakuro, ["kakuro"], "Kakuro", "カックロ"),
    (keywest, ["keywest"], "Key West", "キーウエスト"),
    (koburin, ["koburin"], "Koburin", "コブリン"),
    (korokoro, ["korokoro"], "Korokoro Ball Place", "ころころボールプレース"),
    (kouchoku, ["kouchoku"], "Kouchoku", "交差は直交に限る"),
    (kropki, ["kropki"], "Kropki", "Kropki"),
    (kurarin, ["kurarin"], "Kurarin", "クラリン"),
    (kurodoko, ["kurodoko"], "Kurodoko", "黒どこ"),
    (kuromenbun, ["kuromenbun"], "Kuromenbun", "クロメンブン"),
    (kurotto, ["kurotto"], "Kurotto", "クロット"),
    (lapaz, ["lapaz"], "La Paz", "La Paz"),
    (lightandshadow, ["lightshadow"], "Light and Shadow", "Light and Shadow"),
    (litherslink, ["lither"], "Litherslink", "Litherslink"),
    (lits, ["lits"], "LITS", "LITS"),
    (lixloop, ["lixloop"], "LIX Loop", "LIX Loop"),
    (lohkous, ["lohkous"], "Lohkous", "Lohkous"),
    (loop_special, ["loopsp"], "Loop Special", "環状線スペシャル"),
    (masyu, ["masyu", "mashu"], "Masyu", "ましゅ"),
    (minesweeper, ["mines"], "Minesweeper", "マインスイーパ"),
    (mintonette, ["mintonette"], "Mintonette", "Mintonette"),
    (moonsun, ["moonsun"], "Moon or Sun", "月か太陽"),
    (morningwalk, ["morningwalk"], "Morning Walk", "Morning Walk"),
    (nagenawa, ["nagenawa"], "Nagenawa", "なげなわ"),
    (nanameguri, ["nanameguri"], "Nanameguri", "ななめぐり"),
    (nanro, ["nanro"], "Nanro", "ナンロー"),
    (narrowfence, ["narrow"], "Narrowfence", "Narrowfence"),
    (nikoji, ["nikoji"], "NIKOJI", "NIKOJI"),
    (nikuzuke, ["nikuzuke"], "Nikuzuke", "にくづけ"),
    (nonogram, ["nonogram"], "Nonogram", "お絵かきロジック"),
    (norinori, ["norinori"], "Norinori", "のりのり"),
    (norinuri, ["norinuri"], "Norinori", "海苔ぬり"),
    (nothing, ["nothing"], "All or Nothing", "オールｏｒナッシング"),
    (nothree, ["nothree"], "No Three", "ノースリー"),
    (numcity, ["numcity"], "Number City", "ナンバーシティー"),
    (nurikabe, ["nurikabe"], "Nurikabe", "ぬりかべ", enumerable),
    (nuriloop, ["nuriloop"], "Nurikabe Loop", "面積リンク"),
    (nurimaze, ["nurimaze"], "Nurimaze", "ぬりめいず"),
    (nurimisaki, ["nurimisaki"], "Nurimisaki", "ぬりみさき"),
    (nuritwin, ["nuritwin"], "Nuritwin", "ぬりツイン"),
    (paintarea, ["paintarea"], "Paintarea", "ペイントエリア"),
    (pencils, ["pencils"], "Pencils", "ペンシルズ"),
    (pentominous, ["pentominous"], "Pentominous", "Pentominous"),
    (putteria, ["putteria"], "Putteria", "プッテリア"),
    (railpool, ["railpool"], "Rail Pool", "Rail Pool"),
    (reflect, ["reflect"], "Reflect Link", "リフレクトリンク"),
    (ringring, ["ringring"], "Ring-Ring", "リングリング"),
    (ripple, ["ripple"], "Ripple Effect", "波及効果"),
    (roma, ["roma"], "Roma", "ろーま"),
    (ruleofthree, ["ruleofthree"], "Rule of Three", "Rule of Three"),
    (sansaroad, ["sansaroad"], "Sansa Road", "サンサロード"),
    (sashigane, ["sashigane"], "Sashigane", "さしがね"),
    (school_trip, ["shugaku"], "School Trip", "修学旅行の夜"),
    (sendai, ["sendai"], "Sendai-Miyagi", "宮城県仙台市"),
    (shakashaka, ["shakashaka"], "Shakashaka", "シャカシャカ"),
    (shikaku, ["shikaku"], "Shikaku", "四角に切れ"),
    (shimaguni, ["shimaguni"], "Shimaguni", "島国"),
    (simplegako, ["simplegako"], "Simple Gako", "シンプルガコ"),
    (simpleloop, ["simpleloop"], "Simple Loop", "シンプルループ"),
    (skyscrapers, ["skyscrapers"], "Skyscrapers", "ビルディングパズル"),
    (slalom, ["slalom"], "Slalom", "スラローム"),
    (slashpack, ["slashpack"], "Slash Pack", "Slash Pack"),
    (slitherlink, ["slither", "slitherlink"], "Slitherlink", "スリザーリンク", enumerable),
    (smullyan, ["smullyan"], "Smullyanic Dynasty", "Smullyanic Dynasty"),
    (snake, ["snake"], "Snake", "Snake"),
    (square_jam, ["squarejam"], "Square Jam", "Square Jam"),
    (star_battle, ["starbattle"], "Star Battle", "スターバトル"),
    (statue_park, ["statuepark"], "Statue Park", "Statue Park"),
    (stostone, ["stostone"], "Stostone", "ストストーン"),
    (sudoku, ["sudoku"], "Sudoku", "数独"),
    (sukoro, ["sukoro"], "Sukoro", "数コロ"),
    (tapa, ["tapa"], "Tapa", "Tapa"),
    (tasquare, ["tasquare"], "Tasquare", "たすくえあ"),
    (tents, ["tents"], "Tents", "Tents"),
    (tetrochain_k, ["tetrochaink"], "Tetrochain K", "テトロチェーンK"),
    (tetrochain_y, ["tetrochain"], "Tetrochain Y", "テトロチェーンY"),
    (tetrominous, ["tetrominous"], "Tetrominous", "Tetrominous"),
    (tilecity, ["tilecity"], "Tile City", "タイルシティー"),
    (timebomb, ["timebomb"], "Time Bomb", "時限爆弾"),
    (tontonbeya, ["tontonbeya"], "Tontonbeya", "とんとんべや"),
    (twinarea, ["twinarea"], "Twin Area", "ツインエリア"),
    (urumi_spirals, ["urumi"], "Urumi Spirals", "Urumi Spirals"),
    (usoone, ["usoone"], "Usoone", "ウソワン"),
    (uto, ["uto"], "UTO", "凹凸口"),
    (waterwalk, ["waterwalk"], "Water Walk", "ウォーターウォーク"),
    (yajikazu, ["yajikazu"], "Yajisan-Kazusan", "やじさんかずさん"),
    (yajilin, ["yajilin", "yajirin"], "Yajilin", "ヤジリン"),
    (yajilin_regions, ["yajilin-regions"], "Yajilin (Regions)", "ヘヤジリン"),
    (yajisoko, ["yajisoko"], "Yajisan-Sokoban", "やじさん倉庫番"),
    (yinyang, ["yinyang"], "Yin-Yang", "しろまるくろまる"),
    (yokeimoji, ["yokeimoji"], "Yokeimoji Cross", "余計文字クロス"),
);

#[rustfmt::skip]
kudamono_puzzle_list!(kudamono,
    (akari_regions, ["akari-regional"], "Regional Akari", "Regional Akari"),
    (akari_rgb, ["akari-rgb"], "Akari RGB", "Akari RGB"),
    (cross_border_parity_loop, ["cross-border-parity-loop"], "Cross Border Parity Loop", "Cross Border Parity Loop"),
    (crosswall, ["crosswall"], "Cross Wall", "クロスウォール"),
    (hidato, ["hidoku"], "Hidato", "Hidato"),
    (knossos, ["knossos"], "Knossos", "Knossos"),
    (kropki_pairs, ["kropki-pairs"], "Kropki Pairs", "Kropki Pairs"),
    (letter_weights, ["letter-weights"], "Letter Weights", "Letter Weights"),
    (milktea, ["milk-tea"], "Milk Tea", "Milk Tea"),
    (multiplication_link, ["multiplication-link"], "Multiplication Link", "掛け算リンク"),
    (parrot_loop, ["parrot-loop"], "Parrot Loop", "Parrot Loop"),
    (seiza, ["seiza"], "Seiza", "星座になれたら", ["seiza"]),
    (slicy, ["slicy"], "SLICY", "SLICY"),
    (sniping_arrow, ["sniping-arrow"], "Sniping Arrow", "スナイピングアロー"),
    (soulmates, ["soulmates"], "Soulmates", "ソウルメイツ", ["soulmates"]),
    (spokes, ["spokes"], "Spokes", "Spokes"),
    (tamago_town, ["tamago-town"], "Tamago Town", "Tamago Town"),
    (tetrochain_ctb, ["tetrochain-ctb"], "Tetrochain CTB", "Tetrochain CTB", ["tetroctb"]),
    (the_longest, ["the-longest"], "The Longest", "短辺消失", ["longest"]),
    (tricklayer, ["tricklayer"], "Tricklayer", "Tricklayer"),
    (windows, ["windows"], "Windows", "Windows"),
);

#[rustfmt::skip]
puzzle_list!(penpa_edit,
    (castle_walker, ["castle_walker"], "Castle Walker", "Castle Walker"),
    (exercise, ["exercise"], "Exercise", "Exercise"),
    (nikakoku, ["nikakoku"], "Nikakoku", "Nikakoku"),
    (oneup, ["oneup"], "One Up", "ワンナップ"),
    (pento_loop, ["pento_loop"], "Pento Loop", "Pento Loop"),
    (pyramid, ["pyramid"], "Pyramid", "ピラミッド"),
    (pyramid_climbers, ["pyramid_climbers"], "Pyramid Climbers", "Pyramid Climbers"),
    (road_planning, ["road_planning"], "Road Planning", "道路計画"),
    (tetro_junction, ["tetro_junction"], "Tetro-Junction", "Tetro-Junction"),
    (xsandwich, ["xsandwich"], "X-Sandwich", "X-Sandwich"),
);

pub mod double_lits;
pub mod numlin;
pub mod yoshi;

pub fn dispatch_puzz_link(puzzle_kind: &str, url: &str) -> Option<Result<Board, &'static str>> {
    if let Some(res) = puzz_link::dispatch(puzzle_kind, url) {
        return Some(res);
    }

    if let Some(res) = kudamono::dispatch_pzpr(puzzle_kind, url) {
        return Some(res);
    }

    None
}

pub fn dispatch_puzz_link_enumerate(
    puzzle_kind: &str,
    url: &str,
    num_max_answers: usize,
) -> Option<Result<(Board, Vec<Board>), &'static str>> {
    if puzzle_kind == "numlin" || puzzle_kind == "numberlink" {
        return Some(numlin::enumerate(url, num_max_answers));
    }
    puzz_link::dispatch_enumerate(puzzle_kind, url, num_max_answers)
}

pub fn dispatch_kudamono(
    puzzle_kind: &str,
    puzzle_variant: &str,
    url: &str,
) -> Option<Result<Board, &'static str>> {
    if let Some(res) = kudamono::dispatch_kudamono(puzzle_kind, url) {
        return Some(res);
    }

    if puzzle_kind == "lits" && puzzle_variant == "double" {
        return Some(double_lits::solve(url));
    }

    None
}

pub fn dispatch_penpa_edit(puzzle_kind: &str, url: &str) -> Option<Result<Board, &'static str>> {
    penpa_edit::dispatch(puzzle_kind, url)
}

pub fn dispatch_penpa_edit_enumerate(
    puzzle_kind: &str,
    url: &str,
    num_max_answers: usize,
) -> Option<Result<(Board, Vec<Board>), &'static str>> {
    if puzzle_kind == "yoshi" {
        return Some(yoshi::enumerate(url, num_max_answers));
    }
    penpa_edit::dispatch_enumerate(puzzle_kind, url, num_max_answers)
}

pub fn list_puzzles_for_solve() -> Vec<(String, String)> {
    let mut puzzles = Vec::new();

    puzzles.extend(puzz_link::list_puzzles());

    puzzles.extend(kudamono::list_puzzles());
    puzzles.push(("Double LITS".to_string(), "Double LITS".to_string()));

    puzzles.extend(penpa_edit::list_puzzles());

    puzzles.sort();

    puzzles
}

pub fn list_puzzles_for_enumerate() -> Vec<(String, String)> {
    let mut puzzles = Vec::new();

    puzzles.extend(puzz_link::list_puzzles_enumerate());
    puzzles.extend(penpa_edit::list_puzzles_enumerate());
    puzzles.push((
        "Yoshi's Tetris".to_string(),
        "ヨッシーのテトリス".to_string(),
    ));

    puzzles.sort();

    puzzles
}

pub fn list_penpa_edit_puzzles() -> Vec<(String, String, String)> {
    let mut puzzles = penpa_edit::list_puzzles_with_key();
    puzzles.push((
        "yoshi".to_string(),
        "Yoshi's Tetris".to_string(),
        "ヨッシーのテトリス".to_string(),
    ));
    puzzles
}
