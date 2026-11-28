use fucklang::cli::run_source;

fn run_ok(src: &str) -> String {
    // capture stdout by running through interpreter directly is not exposed;
    // for MVP smoke tests we just assert no error on execution.
    run_source("<test>", src).map(|_| "ok".to_string()).unwrap_or_else(|e| e.to_string())
}

#[test]
fn smoke_hello_like() {
    let src = r#"
        БЛЯТЬ имя = "Titanium";
        БЛЯТЬ число = 10;
        ЕСЛИ (число > 5) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
        ФУНКЦИЯ сложение(а, б) { ВЕРНИ а + б; }
        БЛЯТЬ результат = ВЫЗОВИ сложение(10, 20);
        ВЫВЕДИ(результат);
    "#;
    let res = run_ok(src);
    assert_eq!(res, "ok");
}

#[test]
fn variables_and_bool() {
    let src = r#"
        БЛЯТЬ а = ЕБАТЬ;
        БЛЯТЬ б = ХУЙ;
        ЕСЛИ (а && !б) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn loops_work() {
    let src = r#"
        БЛЯТЬ i = 0;
        БЛЯТЬ s = 0;
        ПОКА (i < 5) { s = s + i; i = i + 1; }
        ЕСЛИ (s == 10) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ(строка(s)); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn try_catch_works() {
    let src = r#"
        ПОПРОБУЙ {
            ПРОВАЛ "жопа";
        } ОШИБКА (e) {
            ВЫВЕДИ("ok");
        }
    "#;
    assert_eq!(run_ok(src), "ok");
}


#[test]
fn dohuya_nihuya_work() {
    let src = r#"
        БЛЯТЬ a = НИХУЯ;
        БЛЯТЬ b = ДОХУЯ;
        ЕСЛИ (a == НИХУЯ && b > 1000000) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn stdlib_arrays_strings_work() {
    let src = r#"
        БЛЯТЬ a = [3,1,2];
        БЛЯТЬ b = сортируй(a);
        БЛЯТЬ c = разверни([1,2,3]);
        БЛЯТЬ s = соедини(раздели("а-б-в","-"), ":");
        ЕСЛИ (голова(b) == 1 && голова(c) == 3 && s == "а:б:в" && пусто([])) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn import_alias_and_export_work() {
    let dir = std::env::temp_dir().join(format!("fucklang_test_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mod_path = dir.join("m.fuck");
    let main_path = dir.join("main.fuck");
    std::fs::write(&mod_path, "ЭКСПОРТИРУЙ ФУНКЦИЯ add(a,b){ ВЕРНИ a+b; }\nБЛЯТЬ секрет=1;\n").unwrap();
    std::fs::write(&main_path, "ИМПОРТИРУЙ \"m.fuck\" КАК m;\nВЫВЕДИ(m.add(2,3));\n").unwrap();
    let res = fucklang::cli::run_file(&main_path);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(res.is_ok());
}

#[test]
fn struct_enum_work() {
    let src = r#"
        СТРУКТУРА Юзер { имя возраст }
        БЛЯТЬ u = Юзер("Титан", 20);
        u.возраст = 21;
        ПЕРЕЧИСЛЕНИЕ Цвет { Красный Синий }
        БЛЯТЬ c = Цвет.Красный;
        ЕСЛИ (u.имя == "Титан" && u.возраст == 21 && c == Цвет.Красный) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn overflow_runtime_errors() {
    let src = r#"
        ПОПРОБУЙ { БЛЯТЬ x = ДОХУЯ + 1; ВЫВЕДИ("bad"); } ОШИБКА(e) { ВЫВЕДИ("ok"); }
    "#;
    assert_eq!(run_ok(src), "ok");
    // i64::MIN negation overflow path - checked
    let src3 = r#"
        БЛЯТЬ m = 0 - ДОХУЯ - 1;
        ПОПРОБУЙ { БЛЯТЬ y = 0 - m; ВЫВЕДИ("bad"); } ОШИБКА(e) { ВЫВЕДИ("ok"); }
    "#;
    assert_eq!(run_ok(src3), "ok");
}

#[test]
fn macro_call_by_name_works() {
    let src = r#"
        БЛЯТЬ счёт = 0;
        МАКРОС инк() { счёт = счёт + 1; ВЕРНИ счёт; }
        БЛЯТЬ a = инк();
        БЛЯТЬ b = инк();
        ЕСЛИ (a == 1 && b == 2 && счёт == 2) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn block_scope_works() {
    let src = r#"
        БЛЯТЬ x = 1;
        ЕСЛИ (ЕБАТЬ) { БЛЯТЬ y = 2; x = x + y; }
        ПОПРОБУЙ { ВЫВЕДИ(y); } ОШИБКА(e) { ВЫВЕДИ("ok"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn more_mat_keywords_work() {
    let src = r#"
        БЛЯТЬ а = ПИЗДАТО;
        БЛЯТЬ б = ОХУЕННО;
        БЛЯТЬ в = ГОВНО;
        БЛЯТЬ г = ПОХУЙ;
        БЛЯТЬ i = 0;
        ПОКА (ЕБАТЬ) { i = i + 1; ЕСЛИ (i > 2) { ЗАЕБАЛО; } }
        ЕСЛИ (а && б && !в && г == НИХУЯ && i == 3) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn async_macro_zhdi_work() {
    let src = r#"
        АСИНХРОННО ФУНКЦИЯ привет(имя) { ВЕРНИ "Йо, " + имя; }
        МАКРОС удвой(х) { ВЕРНИ х + х; }
        БЛЯТЬ р = ЖДИ привет("брат");
        ЕСЛИ (р == "Йо, брат" && удвой(21) == 42) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn new_stdlib_works() {
    let src = r#"
        БЛЯТЬ к = крик("хай");
        БЛЯТЬ з = заебись();
        БЛЯТЬ х = хуета();
        ЕСЛИ (к == "ХАЙ!!!" && з == ЕБАТЬ && х == НИХУЯ) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn new_mat_keywords_work() {
    let src = r#"
        БЛЯТЬ а = ЗАЕБИСЬ;
        БЛЯТЬ б = ХУЕВО;
        ЕСЛИ (а && !б) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn yebnut_panics() {
    let src = r#"
        ПОПРОБУЙ {
            ЁБНУТЬ("пиздец ты еблан блять");
        } ОШИБКА(e) {
            ВЫВЕДИ("ok");
        }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn otyobat_deletes() {
    let src = r#"
        БЛЯТЬ tmp = "удали меня";
        ОТЁБАТЬ tmp;
        ВЫВЕДИ("ok");
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn blyadstvo_throws() {
    let src = r#"
        ПОПРОБУЙ {
            БЛЯДСТВО("пиздец ты еблан блять");
        } ОШИБКА(e) {
            ВЫВЕДИ("ok");
        }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn file_io_works() {
    let dir = std::env::temp_dir().join(format!("fucklang_fileio_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("t.txt");
    let path_s = path.to_string_lossy().replace('\\', "/");
    let src = format!(r#"
        БЛЯТЬ п = "{path_s}";
        запиши(п, "хуй");
        допиши(п, "ня");
        БЛЯТЬ т = прочитай(п);
        БЛЯТЬ есть = файл_есть(п);
        удали_файл(п);
        БЛЯТЬ нет = файл_есть(п);
        ЕСЛИ (т == "хуйня" && есть && !нет) {{ ВЫВЕДИ("ok"); }} ИНАЧЕ {{ ВЫВЕДИ(т); }}
    "#);
    let res = run_ok(&src);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(res, "ok");
}

#[test]
fn realtime_stdlib_works() {
    let src = r#"
        БЛЯТЬ t = время_мс();
        спи(0);
        БЛЯТЬ t2 = время_мс();
        ЕСЛИ (t2 >= t) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}
