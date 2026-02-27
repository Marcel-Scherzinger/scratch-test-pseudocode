use scratch_test_pseudocode::*;
use smodel::ProjectDoc;

#[test]
fn read_fac() {
    let json = smodel::json_from_sb3_file("sb3/fac.sb3").unwrap();
    let doc = ProjectDoc::from_json(&json).unwrap();
    let init = smodel::Id::from("|y#}h{Co1=A7wikU:Ohm");
    let strat = StringifyBlocks::new(&doc);
    let str = StrProgram::new(&strat, &init);

    let v = str.collect::<Result<String, _>>();
    let _v = v.unwrap();
    // panic!("{_v}");
}

#[test]
fn read_multiple_entry_points() {
    let json = smodel::json_from_sb3_file("sb3/my-blocks.sb3").unwrap();
    let doc = ProjectDoc::from_json(&json).unwrap();

    let strat = StringifyBlocks::new(&doc);
    let iter = stringify_all_entry_points(&strat, &doc);

    let _res = itertools::Itertools::intersperse(iter, Ok("\n\n".to_string()))
        .collect::<Result<String, _>>()
        .unwrap();

    // panic!("{_res}");
}
