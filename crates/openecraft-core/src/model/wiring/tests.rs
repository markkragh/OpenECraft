use super::*;

#[test]
fn wire_labels_read_live_attributes_and_keep_their_position_when_rebased() {
    let mut wire = Wire {a:p(10.,20.),b:p(50.,20.),core:"BN".into(),..Default::default()};
    let mut label = WireLabel {along:0.25,offset:p(-0.5,-0.25),..Default::default()};
    assert_eq!(label.text(&wire),"BN");
    wire.core="BU".into();
    assert_eq!(label.text(&wire),"BU");
    let position = label.position(&wire);
    label.rebase(&wire,p(80.,20.),p(10.,20.));
    wire.a=p(80.,20.);wire.b=p(10.,20.);
    assert_eq!(label.position(&wire),position);
    assert!(label.is_valid());
    label.along=f32::NAN;
    assert!(!label.is_valid());
}

#[test]
fn a_label_shows_the_cross_section_or_the_wire_type_of_its_wire() {
    let mut wire = Wire { a: p(10., 20.), b: p(50., 20.), cross_section: "1.5 mm²".into(), wire_type: "H07V-K".into(), ..Default::default() };
    let size = WireLabel { kind: WireLabelKind::CrossSection, ..Default::default() };
    let kind = WireLabel { kind: WireLabelKind::WireType, ..Default::default() };
    assert_eq!(size.text(&wire), "1.5 mm²");
    assert_eq!(kind.text(&wire), "H07V-K");
    wire.cross_section = "2.5 mm²".into();
    assert_eq!(size.text(&wire), "2.5 mm²");
}
