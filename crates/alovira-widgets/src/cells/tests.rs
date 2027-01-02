use super::*;

fn at(name: &str) -> GridCell {
    Cells::cell(name).unwrap()
}

fn sheet(texts: &[(&str, &str)]) -> Cells {
    Cells::with(100, 30, texts.iter().map(|(name, text)| (at(name), *text)))
}

/// What a formula shows beside some cells.
fn result(formula: &str) -> String {
    let cells = sheet(&[
        ("A1", "1"),
        ("A2", "2"),
        ("A3", "3"),
        ("B1", "Rome"),
        ("B2", "Oslo"),
        ("B3", "rome"),
        ("C1", "10"),
        ("C2", "20"),
        ("C3", "30"),
        ("D1", "TRUE"),
        ("D2", "=1/0"),
        ("Z9", formula),
    ]);
    cells.shown(at("Z9")).into_owned()
}

#[test]
fn formulas_are_worked_out() {
    for (formula, shown) in [
        ("=1+2*3", "7"),
        ("=(1+2)*3", "9"),
        ("=2^3^2", "64"),
        ("=-2^2", "4"),
        ("=5-3-1", "1"),
        ("=50%", "0.5"),
        ("=-50%", "-0.5"),
        ("=1e3+.5", "1000.5"),
        ("= A1 + a2 ", "3"),
        ("=\"a\"&\"\"\"b\"&1", "a\"b1"),
        ("=1<2", "TRUE"),
        ("=B1=B3", "TRUE"),
        ("=1<>1", "FALSE"),
        ("=\"b\">\"A\"", "TRUE"),
        ("=1+TRUE", "2"),
        ("=\"3\"*2", "6"),
        ("=Y1", "0"),
        ("=Y1=\"\"", "TRUE"),
        ("=1&1=11", "FALSE"),
        ("=", "="),
        ("=0.1+0.2=0.3", "FALSE"),
    ] {
        assert_eq!(result(formula), shown, "{formula}");
    }
}

#[test]
fn functions_work_like_elsewhere() {
    for (formula, shown) in [
        ("=SUM(A1:A3)", "6"),
        ("=SUM(A3:A1, 4; 5)", "15"),
        ("=sum(A1:B3)", "6"),
        ("=AVERAGE(A1:A3)", "2"),
        ("=MEDIAN(A1:A2)", "1.5"),
        ("=MIN(A1:C3)", "1"),
        ("=MAX(Y1:Y9)", "0"),
        ("=COUNT(A1:D1)", "2"),
        ("=COUNTA(A1:D1)", "4"),
        ("=COUNTA(Y1:Y9)", "0"),
        ("=PRODUCT(A1:A3)", "6"),
        ("=IF(A1>5, \"much\", \"little\")", "little"),
        ("=IF(A1, A2, 1/0)", "2"),
        ("=IF(FALSE, 1)", "FALSE"),
        ("=IFERROR(1/0, \"none\")", "none"),
        ("=IFERROR(D2, 7)", "7"),
        ("=AND(A1:A3, D1)", "TRUE"),
        ("=OR(FALSE, 0)", "FALSE"),
        ("=NOT(0)", "TRUE"),
        ("=ROUND(2.345, 2)", "2.35"),
        ("=ROUND(2.5)", "3"),
        ("=MOD(-1, 3)", "2"),
        ("=INT(-1.5)", "-2"),
        ("=SQRT(9)+ABS(-1)+POWER(2,3)", "12"),
        ("=ROUND(PI(), 4)", "3.1416"),
        ("=LEN(\"añb\")", "3"),
        ("=LEFT(B1)&RIGHT(B1, 2)&MID(B1, 2, 1)", "Rmeo"),
        ("=RIGHT(B1, 99)", "Rome"),
        ("=TRIM(\"  a   b \")", "a b"),
        ("=UPPER(B1)&LOWER(\"X\")", "ROMEx"),
        ("=CONCAT(B1:B2, \"!\")", "RomeOslo!"),
        ("=SUMIF(B1:B3, \"rome\", C1:C3)", "40"),
        ("=SUMIF(A1:A3, \">=2\")", "5"),
        ("=COUNTIF(B1:B3, \"<>Rome\")", "1"),
        ("=COUNTIF(A1:A3, 2)", "1"),
        ("=AVERAGEIF(A1:A3, \"<3\", C1:C3)", "15"),
        ("=VLOOKUP(2, A1:C3, 3, FALSE)", "20"),
        ("=VLOOKUP(2.9, A1:C3, 2)", "Oslo"),
    ] {
        assert_eq!(result(formula), shown, "{formula}");
    }
}

/// One cell is like several: what is no number in it does not count.
#[test]
fn a_function_reads_one_cell_as_it_reads_several() {
    for (one, several) in [
        ("=AVERAGE(A1, Y1)", "=AVERAGE(A1:A1, Y1:Y1)"),
        ("=MIN(A1, Y1)", "=MIN(A1:A1, Y1:Y1)"),
        ("=MEDIAN(A3, Y1)", "=MEDIAN(A3:A3, Y1:Y1)"),
        ("=PRODUCT(A3, Y1)", "=PRODUCT(A3:A3, Y1:Y1)"),
        ("=PRODUCT(Y1)", "=PRODUCT(Y1:Y1)"),
        ("=SUM(A1, B1, D1)", "=SUM(A1:A1, B1:B1, D1:D1)"),
        ("=SUM(A1, D2)", "=SUM(A1:A1, D2:D2)"),
        ("=AND(A1, B1, Y1)", "=AND(A1:A1, B1:B1, Y1:Y1)"),
        ("=OR(Y1)", "=OR(Y1:Y1)"),
        ("=COUNT(A1, B1, Y1)", "=COUNT(A1:A1, B1:B1, Y1:Y1)"),
        ("=SUMIF(A2, 2)", "=SUMIF(A2:A2, 2)"),
        ("=SUMIF(A1:A3, \">1\", C1)", "=SUMIF(A1:A3, \">1\", C1:C3)"),
        ("=AVERAGEIF(A1, 1, C1)", "=AVERAGEIF(A1:A1, 1, C1:C1)"),
        ("=VLOOKUP(1, A1, 1)", "=VLOOKUP(1, A1:A1, 1)"),
    ] {
        assert_eq!(result(one), result(several), "{one}");
    }
    assert_eq!(result("=AVERAGE(A1, A3, Y1, B1)"), "2");
    assert_eq!(result("=SUM(A1, \"Rome\")"), "#VALUE!", "a text in the formula itself is wrong");
    assert_eq!(result("=SUMIF(A1:A3, \">1\", C1)"), "50");
    assert_eq!(result("=PRODUCT(Y1:Y9)"), "0");
    // The first cell to add up names the others, which may be formulas that are worked out before.
    let cells = sheet(&[("A1", "1"), ("A2", "1"), ("B1", "=SUMIF(A1:A2,1,C1)"), ("C2", "=2+3")]);
    assert_eq!(cells.shown(at("B1")), "5");
}

#[test]
fn a_part_of_a_hundred_is_the_same_everywhere() {
    for n in 0..1000 {
        let written = format!("{n}%");
        let cells = sheet(&[("A1", &written), ("A2", &format!("=A1={written}"))]);
        assert_eq!(cells.shown(at("A2")), "TRUE", "{written}");
    }
}

#[test]
fn what_cannot_be_worked_out_says_why() {
    for (formula, shown) in [
        ("=1/0", "#DIV/0!"),
        ("=AVERAGE(Y1:Y9)", "#DIV/0!"),
        ("=MOD(1,0)", "#DIV/0!"),
        ("=SUM(D1:D3)", "#DIV/0!"),
        ("=NOTHING(1)", "#NAME?"),
        ("=word", "#NAME?"),
        ("=IFERROR(NOTHING(1), 2)", "2"),
        ("=A999", "#REF!"),
        ("=SUM(A1:A999)", "#REF!"),
        ("=#REF!+1", "#REF!"),
        ("=SUM(#REF!:A2)", "#REF!"),
        ("=B1+1", "#VALUE!"),
        ("=A1:A3", "#VALUE!"),
        ("=A1:A3*2", "#VALUE!"),
        ("=SQRT(-1)", "#NUM!"),
        ("=10^999", "#NUM!"),
        ("=VLOOKUP(9, A1:C3, 2, FALSE)", "#N/A"),
        ("=VLOOKUP(0, A1:C3, 2)", "#N/A"),
        ("=VLOOKUP(1, A1:C3, 4, FALSE)", "#REF!"),
        ("=1+", "#ERROR!"),
        ("=(1", "#ERROR!"),
        ("=1 2", "#ERROR!"),
        ("=SUM()", "#ERROR!"),
        ("=\"open", "#ERROR!"),
        ("=A1:", "#ERROR!"),
        ("=1,2", "#ERROR!"),
        ("=€", "#ERROR!"),
        ("=Z9", "#CYCLE!"),
        ("=SUM(A1:Z20)", "#CYCLE!"),
    ] {
        assert_eq!(result(formula), shown, "{formula}");
    }
}

#[test]
fn a_change_goes_through_every_formula() {
    let mut cells = sheet(&[("A1", "2"), ("B1", "=A1*2"), ("C1", "=B1+A1"), ("D1", "=SUM(A1:C1)")]);
    assert_eq!(cells.value(at("D1")), &CellValue::Number(12.0));
    cells.set(at("A1"), "3");
    assert_eq!(cells.value(at("D1")), &CellValue::Number(18.0));
    cells.set(at("A1"), "=D1");
    for name in ["A1", "B1", "C1", "D1"] {
        assert_eq!(cells.shown(at(name)), "#CYCLE!", "{name}");
    }
    cells.set(at("A1"), "1");
    assert_eq!(cells.shown(at("D1")), "6", "a circle that is gone is forgotten");
}

#[test]
fn only_a_circle_is_one() {
    let cells = sheet(&[("A1", "=B1"), ("B1", "=A1"), ("C1", "=A1+1"), ("D1", "=E1"), ("E1", "4")]);
    assert_eq!(cells.shown(at("A1")), "#CYCLE!");
    assert_eq!(cells.shown(at("C1")), "#CYCLE!", "it has no result either");
    assert_eq!(cells.shown(at("D1")), "4");
}

#[test]
fn changes_are_undone() {
    let mut cells = sheet(&[("A1", "1"), ("A2", "=A1+1")]);
    assert!(!cells.can_undo());
    cells.change([(at("A1"), "5"), (at("B1"), "x"), (at("A1"), "6")]);
    assert_eq!(cells.shown(at("A2")), "7");
    assert!(cells.undo().contains(&at("B1")));
    assert_eq!((cells.shown(at("A2")), cells.text(at("B1"))), ("2".into(), ""));
    cells.redo();
    assert_eq!((cells.shown(at("A2")), cells.text(at("B1"))), ("7".into(), "x"));
    cells.undo();
    cells.set(at("A1"), "1");
    assert!(cells.can_redo(), "nothing changed");
    cells.set(at("A1"), "9");
    assert!(!cells.can_redo() && cells.can_undo());
    assert!(cells.redo().is_empty());
    cells.set(at("AZ1"), "outside");
    assert_eq!(cells.written().count(), 2);
}

#[test]
fn a_long_row_of_formulas_is_no_problem() {
    let cell = |row| GridCell { row, column: 0 };
    let texts = (0..50_000).map(|row| match row {
        0 => (cell(0), "1".to_string()),
        _ => (cell(row), format!("=A{row}+1")),
    });
    let mut cells = Cells::with(50_000, 1, texts);
    assert_eq!(cells.value(cell(49_999)), &CellValue::Number(50_000.0));
    cells.set(cell(0), "=A50000");
    assert_eq!(cells.shown(cell(25_000)), "#CYCLE!");
}

#[test]
fn a_number_keeps_its_digits_in_a_text() {
    for (number, shown, text) in [
        ("=12345678901.25", "12345678901", "12345678901.25"),
        ("=0.1+0.2", "0.3", "0.3"),
        ("=1/3", "0.3333333333", "0.333333333333333"),
        ("=-1234567890123456", "-1.23457E15", "-1.23456789012346E15"),
        ("=250", "250", "250"),
    ] {
        let cells = sheet(&[("A1", number), ("B1", "=A1&\"\""), ("C1", "=CONCAT(A1:A1)")]);
        let all = ["A1", "B1", "C1"].map(|c| cells.shown(at(c)).into_owned());
        assert_eq!(all, [shown, text, text]);
    }
}

/// Whatever is written, it ends with a value.
#[test]
fn nonsense_does_no_harm() {
    let parts = [
        "A1", "B2", ":", "(", ")", ",", "+", "-", "*", "^", "%", "&", "<>", "1", ".5", "1e9",
        "\"x\"", "\"", "SUM", "IF", "LEFT", "MID", "VLOOKUP", "ROUND", "$", "é", "#REF!", " ",
        "Z99", "=",
    ];
    let mut seed = 7_u64;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % n
    };
    for _ in 0..20_000 {
        let long = next(12);
        let text = (0..long).fold("=".to_string(), |t, _| t + parts[next(parts.len())]);
        let cells = sheet(&[("A1", "2"), ("B2", &text)]);
        cells.shown(at("B2"));
        Cells::moved(&text, at("B2"), at("A1"));
    }
}

#[test]
fn empty_cells_of_a_large_range_cost_nothing() {
    let texts = [
        ("B7", "4"),
        ("A2", "1"),
        ("A900000", "5"),
        ("C2", "x"),
        ("C7", "=A2+1"),
        ("AB1", "=SUM(A1:Z2000000)"),
        ("AB2", "=COUNTA(A1:Z2000000)"),
        ("AB3", "=COUNTIF(A1:Z2000000,\"<>x\")"),
        ("AB4", "=CONCAT(A1:Z2000000)"),
        ("AB5", "=SUMIF(A1:A2000000,\">0\",C1:C2000000)"),
        ("AB6", "=SUMIF(B1:B2000000,\"<>4\",A1:A2000000)"),
        ("AB7", "=VLOOKUP(5,A1:C2000000,1,FALSE)"),
        ("AB8", "=VLOOKUP(3,A1:C2000000,3)"),
        ("AB9", "=VLOOKUP(Z1,A1:C2000000,1)"),
        ("AB10", "=OR(A1:Z2000000)"),
    ];
    let since = std::time::Instant::now();
    let cells = Cells::with(2_000_000, 30, texts.map(|(name, text)| (at(name), text)));
    let took = since.elapsed();
    let shown: Vec<_> = (1..=10).map(|i| cells.shown(at(&format!("AB{i}")))).collect();
    let all = ["12", "5", "51999999", "1x425", "0", "6", "5", "x", "0", "TRUE"];
    assert_eq!(shown, all);
    assert!(took.as_secs_f32() < 1.0, "{took:?}");
}

#[test]
fn a_formula_does_not_copy_what_it_reads() {
    let long = "a".repeat(1_000_000);
    let many = format!("=COUNTA({})", vec!["A1"; 5000].join(","));
    let since = std::time::Instant::now();
    let cells = sheet(&[("A1", &long), ("B1", &many)]);
    let took = since.elapsed();
    assert_eq!(cells.shown(at("B1")), "5000");
    assert!(took.as_secs_f32() < 1.0, "{took:?}");
}

/// Only what depends on a change is worked out again, which has to give the same as all of it.
#[test]
fn a_change_gives_the_same_as_a_new_sheet() {
    const SIDE: usize = 7;
    let mut seed = 7u64;
    let mut random = |below: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % below
    };
    let all = || (0..SIDE * SIDE).map(|i| GridCell { row: i / SIDE, column: i % SIDE });
    for round in 0..60 {
        let mut cells = Cells::new(SIDE, SIDE);
        for step in 0..60 {
            let mut name = || Cells::name(GridCell { row: random(SIDE), column: random(SIDE) });
            let (a, b, c) = (name(), name(), name());
            let text = match random(12) {
                0 | 1 => String::new(),
                2..=4 => random(9).to_string(),
                5 => format!("={a}+{b}"),
                6 => format!("=SUM({a}:{b})"),
                7 => format!("=SUMIF({a}:{b},\">2\",{c})"),
                8 => format!("=IF({a}>3,{b},{c})"),
                9 => format!("=VLOOKUP({a},{b}:{c},2,FALSE)"),
                10 => format!("=COUNT({a}:{b})&{c}"),
                _ => format!("=IFERROR({a}/{b},SUM({b}:{c}))"),
            };
            if random(8) == 0 {
                _ = if random(2) == 0 { cells.undo() } else { cells.redo() };
            } else {
                let cell = GridCell { row: random(SIDE), column: random(SIDE) };
                cells.set(cell, text);
            }
            let written = cells.written().map(|(c, text)| (c, text.to_owned()));
            let new = Cells::with(SIDE, SIDE, written.collect::<Vec<_>>());
            for cell in all() {
                let at = format!("round {round}, step {step}, {}", Cells::name(cell));
                assert_eq!(cells.shown(cell), new.shown(cell), "{at}: {}", cells.text(cell));
            }
        }
    }
}

/// Wide ranges are noted in another way than narrow ones.
#[test]
fn a_change_reaches_formulas_about_many_columns() {
    let mut cells = Cells::with(20, 100, [(at("A9"), "=SUM(A1:CV5)"), (at("B9"), "=A9*2")]);
    cells.set(at("CV5"), "4");
    assert_eq!(cells.shown(at("B9")), "8");
    cells.set(at("CV6"), "4");
    cells.set(at("A9"), "=SUM(A1:CV6)");
    assert_eq!(cells.shown(at("B9")), "16");
    cells.set(at("A9"), "1");
    cells.set(at("CV5"), "");
    assert_eq!(cells.shown(at("B9")), "2");
}
