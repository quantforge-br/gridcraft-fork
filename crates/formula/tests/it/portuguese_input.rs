//! Brazilian Portuguese formulas: entry and display syntax.
use gridcraft_formula::FormulaLocale::{self, PtBr};
use gridcraft_formula::{parse, parse_input, print, print_input};

fn canonical(src: &str, locale: FormulaLocale) -> String {
    print(&parse_input(src, locale, |_| false).unwrap_or_else(|e| panic!("{locale:?} `{src}`: {e}")))
}

fn shown(canonical: &str, locale: FormulaLocale) -> String {
    print_input(&parse(canonical).unwrap(), locale, |_| false).unwrap()
}

#[test]
fn portuguese_formulas_read_and_show_like_brazilian_excel() {
    for (local, english) in [
        ("SE(VERDADEIRO;SOMA(1,5;2);#N/D)", "IF(TRUE,SUM(1.5,2),#N/A)"),
        ("PROCV(A2;Tabela1[#Tudo];2;FALSO)", "VLOOKUP(A2,Tabela1[#All],2,FALSE)"),
        ("SOMA({1\\2;3\\4})", "SUM({1,2;3,4})"),
    ] {
        assert_eq!(canonical(local, PtBr), english, "entry");
        assert_eq!(shown(english, PtBr), local, "display");
    }
}

#[test]
fn functions_passed_by_name_and_malformed_input() {
    assert!(PtBr.aliases().len() > 350);
    assert_eq!(canonical("AGRUPARPOR(A2:A9;B2:B9;soma)", PtBr), "GROUPBY(A2:A9,B2:B9,SUM)");
    assert_eq!(shown("_xlfn.GROUPBY(A2:A9,B2:B9,_xleta.SUM)", PtBr), "AGRUPARPOR(A2:A9;B2:B9;SOMA)");
    for bad in ["SOMA(1,", "{SOMA(1)}"] {
        assert!(parse_input(bad, PtBr, |_| false).is_err(), "{bad}");
    }
}

#[test]
fn current_spelling_is_shown_and_the_diaeresis_is_accepted_on_entry() {
    for (typed, english) in [
        ("FREQÜÊNCIA(A1:A9;B1:B3)", "FREQUENCY(A1:A9,B1:B3)"),
        ("frequência(A1:A9;B1:B3)", "FREQUENCY(A1:A9,B1:B3)"),
        ("SOMASEQÜÊNCIA(2;0;1;C1:C3)", "SERIESSUM(2,0,1,C1:C3)"),
        ("SOMASEQUÊNCIA(2;0;1;C1:C3)", "SERIESSUM(2,0,1,C1:C3)"),
    ] {
        assert_eq!(canonical(typed, PtBr), english, "{typed}");
    }
    assert_eq!(shown("FREQUENCY(A1:A9,B1:B3)+SERIESSUM(2,0,1,C1:C3)", PtBr), "FREQUÊNCIA(A1:A9;B1:B3)+SOMASEQUÊNCIA(2;0;1;C1:C3)");
    // Only the listed names: SEQUENCE has no diaeresis, and other languages don't read them.
    assert_eq!(canonical("SEQUÊNCIA(3)", PtBr), "SEQUENCE(3)");
    assert_eq!(canonical("SEQÜÊNCIA(3)", PtBr), "SEQÜÊNCIA(3)");
    assert_eq!(FormulaLocale::Es.canonical_name("FREQÜÊNCIA"), "FREQÜÊNCIA");
}
