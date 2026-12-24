use smart_road::components::Vec2;

#[test]
fn add_two_vectors() {
    let res = Vec2::new(1.0, 2.0) + Vec2::new(3.0, 4.0);
    assert_eq!(res, Vec2::new(4.0, 6.0));
}

#[test]
fn subtracts_two_vectors() {
    let result = Vec2::new(5.0, 7.0) - Vec2::new(2.0, 3.0);
    assert_eq!(result, Vec2::new(3.0, 4.0));
}

#[test]
fn calculates_length() {
    assert_eq!(Vec2::new(3.0, 4.0).length(), 5.0);
}