//! Port of nbt-studio-tests/SetEqualTo.cs — in-place content updates that
//! preserve identity/structure where possible.

use fnbt::{NbtCompound, NbtList, NbtTag};

fn compound(entries: Vec<(&str, NbtTag)>) -> NbtCompound {
    let mut c = NbtCompound::new();
    for (name, tag) in entries {
        c.set(name, tag);
    }
    c
}

fn assert_identical(c1: &NbtTag, c2: &NbtTag) {
    // the C# test compares ToString() (pretty print); names live in parents
    // here, so compare pretty-printed structure
    let s1 = c1.to_pretty_string();
    let s2 = c2.to_pretty_string();
    assert_eq!(s1, s2);
}

#[test]
fn keep_same_names() {
    let mut changing = compound(vec![
        ("a", NbtTag::Byte(0)),
        ("b", NbtTag::Byte(1)),
        ("c", NbtTag::Byte(2)),
    ]);
    let template = compound(vec![
        ("a", NbtTag::Byte(10)),
        ("b", NbtTag::Byte(11)),
        ("c", NbtTag::Byte(12)),
    ]);
    let names_before: Vec<String> = changing.names().map(|s| s.to_string()).collect();

    changing.set_compound_equal_to(&template);

    let names_after: Vec<String> = changing.names().map(|s| s.to_string()).collect();
    assert_eq!(names_before, names_after);
    assert_identical(&NbtTag::Compound(changing), &NbtTag::Compound(template));
}

#[test]
fn same_name_different_type() {
    let mut changing = compound(vec![("test", NbtTag::Int(3))]);
    let template = compound(vec![("test", NbtTag::String("value".into()))]);

    changing.set_compound_equal_to(&template);

    assert_identical(&NbtTag::Compound(changing), &NbtTag::Compound(template));
}

#[test]
fn nested_changing() {
    let mut inner = NbtCompound::new();
    inner.set("int", NbtTag::Int(3));
    inner.set("short", NbtTag::Short(4));
    let mut changing = NbtCompound::new();
    changing.set("test", NbtTag::Compound(inner));
    let template = compound(vec![("double", NbtTag::Double(3.0))]);

    changing.set_compound_equal_to(&template);

    assert_identical(&NbtTag::Compound(changing), &NbtTag::Compound(template));
}

#[test]
fn nested_template() {
    let mut changing = NbtCompound::new();
    changing.set("double", NbtTag::Double(3.0));
    let mut inner = NbtCompound::new();
    inner.set("int", NbtTag::Int(3));
    inner.set("short", NbtTag::Short(4));
    let template = compound(vec![("test", NbtTag::Compound(inner))]);

    changing.set_compound_equal_to(&template);

    assert_identical(&NbtTag::Compound(changing), &NbtTag::Compound(template));
}

#[test]
fn new_order() {
    let mut changing = compound(vec![
        ("a", NbtTag::Byte(1)),
        ("b", NbtTag::Byte(2)),
        ("c", NbtTag::Byte(3)),
    ]);
    let template = compound(vec![
        ("b", NbtTag::Byte(2)),
        ("c", NbtTag::Byte(3)),
        ("a", NbtTag::Byte(1)),
    ]);
    let mut names_before: Vec<(String, NbtTag)> =
        changing.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();

    changing.set_compound_equal_to(&template);

    let names_after: Vec<(String, NbtTag)> =
        changing.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    // same set of tags, new order
    names_before.sort_by(|a, b| a.0.cmp(&b.0));
    let mut names_after_sorted = names_after.clone();
    names_after_sorted.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(names_before, names_after_sorted);
    assert_identical(&NbtTag::Compound(changing), &NbtTag::Compound(template));
}

#[test]
fn numeric_lists() {
    let mut changing = NbtList::new();
    for v in 1..=5i16 {
        changing.add(NbtTag::Short(v));
    }
    let mut template = NbtList::new();
    for v in [10i16, 20, 30, 40, 50] {
        template.add(NbtTag::Short(v));
    }

    changing.set_list_equal_to(&template);

    assert_eq!(changing.len(), 5);
    for (i, v) in [10i16, 20, 30, 40, 50].iter().enumerate() {
        assert_eq!(changing.get(i).unwrap().short_value().unwrap(), *v);
    }
}

#[test]
fn longer_list() {
    let mut changing = NbtList::new();
    changing.add(NbtTag::Short(1));
    changing.add(NbtTag::Short(2));
    let mut template = NbtList::new();
    for v in 1..=5i16 {
        template.add(NbtTag::Short(v));
    }

    changing.set_list_equal_to(&template);

    assert_eq!(changing.len(), 5);
    for (i, v) in [1i16, 2, 3, 4, 5].iter().enumerate() {
        assert_eq!(changing.get(i).unwrap().short_value().unwrap(), *v);
    }
}

#[test]
fn shorter_list() {
    let mut changing = NbtList::new();
    for v in 1..=5i16 {
        changing.add(NbtTag::Short(v));
    }
    let mut template = NbtList::new();
    template.add(NbtTag::Short(1));
    template.add(NbtTag::Short(2));

    changing.set_list_equal_to(&template);

    assert_eq!(changing.len(), 2);
    assert_eq!(changing.get(0).unwrap().short_value().unwrap(), 1);
    assert_eq!(changing.get(1).unwrap().short_value().unwrap(), 2);
}

#[test]
fn list_of_compounds() {
    let mut c1 = NbtCompound::new();
    c1.set("test", NbtTag::Byte(3));
    let mut changing = NbtList::new();
    changing.add(NbtTag::Compound(c1));
    changing.add(NbtTag::Compound(NbtCompound::new()));

    let mut t1 = NbtCompound::new();
    t1.set("test", NbtTag::Byte(10));
    let mut template = NbtList::new();
    template.add(NbtTag::Compound(t1.clone()));
    template.add(NbtTag::Compound(t1.clone()));
    template.add(NbtTag::Compound(t1.clone()));

    changing.set_list_equal_to(&template);
    assert_identical(&NbtTag::List(changing.clone()), &NbtTag::List(template.clone()));
    // first compound survived in place and got updated
    assert_eq!(
        changing.get(0).unwrap().as_compound().unwrap().get("test").unwrap().byte_value().unwrap(),
        10
    );
}

#[test]
fn list_of_lists() {
    let mut l1 = NbtList::new();
    l1.add(NbtTag::Byte(3));
    let mut changing = NbtList::new();
    changing.add(NbtTag::List(l1));
    changing.add(NbtTag::List(NbtList::new()));

    let mut t1 = NbtList::new();
    t1.add(NbtTag::Byte(10));
    let mut template = NbtList::new();
    template.add(NbtTag::List(t1.clone()));
    template.add(NbtTag::List(t1.clone()));
    template.add(NbtTag::List(t1.clone()));

    changing.set_list_equal_to(&template);
    assert_identical(&NbtTag::List(changing.clone()), &NbtTag::List(template.clone()));
    assert_eq!(
        changing.get(0).unwrap().as_list().unwrap().get(0).unwrap().byte_value().unwrap() as i8,
        10
    );
}

#[test]
fn compound_of_lists() {
    fn make_list(t: fn(i8) -> NbtTag) -> NbtList {
        let mut l = NbtList::new();
        for v in 1..=3i8 {
            l.add(t(v));
        }
        l
    }
    let mut changing = NbtCompound::new();
    changing.set("a", NbtTag::List(make_list(|v| NbtTag::Byte(v))));
    changing.set("b", NbtTag::List(make_list(|v| NbtTag::Short(v as i16))));
    changing.set("c", NbtTag::List(make_list(|v| NbtTag::Int(v as i32))));

    let mut la = NbtList::new();
    for v in 1..=4i8 {
        la.add(NbtTag::Byte(v));
    }
    let mut lb = NbtList::new();
    let mut lc = NbtList::new();
    lc.add(NbtTag::Long(1));
    let mut template = NbtCompound::new();
    template.set("a", NbtTag::List(la));
    template.set("b", NbtTag::List(lb));
    template.set("c", NbtTag::List(lc));

    changing.set_compound_equal_to(&template);
    assert_identical(&NbtTag::Compound(changing.clone()), &NbtTag::Compound(template.clone()));
    let a = changing.get("a").unwrap().as_list().unwrap();
    assert_eq!(a.len(), 4);
    assert_eq!(a.get(0).unwrap().byte_value().unwrap(), 1);
}
