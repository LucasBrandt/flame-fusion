use graph_demo::shout;

mod nested {
    #[test]
    fn sees_the_library() {
        assert!(super::shout("x").ends_with('!'));
    }
}

#[test]
fn uses_a_dependency() {
    assert_eq!(shapes::describe(&shapes::point!(1)), "point #1");
}
