use skate2_core::stilwater::{COLORS, METALS, Mesh, material, pack, wear_label};

#[test]
fn source_lists_are_disjoint_even_for_matching_names() {
    let item = |label: &str| Mesh {
        label: label.into(),
        vertices: vec![],
        indices: vec![],
    };
    for (site, source, raw, visible) in [
        (0, 1, "Classic", "Classic"),
        (1, 1, "Purple", "Purple"),
        (2, 1, "SR1 Stud", "Stud"),
        (2, 2, "SR2 Stud", "Stud"),
        (18, 2, "SR2 Bridge", "Bridge"),
        (19, 2, "Rectangle", "Rectangle"),
    ] {
        let mesh = item(raw);
        assert_eq!(wear_label(site, 0, &mesh), None);
        assert_eq!(wear_label(site, source, &mesh), Some(visible));
        assert_eq!(wear_label(site, 3 - source, &mesh), None);
    }
}

#[test]
fn correct_channels_and_metal_catalogue() {
    let item = |label: &str| Mesh {
        label: label.into(),
        vertices: vec![],
        indices: vec![],
    };
    let rectangular = material(19, &item("Rectangle"), [2, 4, 8, 1]);
    assert_eq!(rectangular.count, 1);
    assert_eq!(rectangular.rgb(0), COLORS[1].1);
    assert_eq!(METALS[rectangular.metal() as usize].0, "Bronze");
    let embroidered = material(19, &item("Maero"), [2, 4, 8, 1]);
    assert_eq!(embroidered.count, 3);
    assert_eq!(embroidered.colors, [1, 3, 7]);
    assert!(embroidered.metals.is_empty());
    assert_eq!(material(2, &item("SR1 Stud"), [255; 4]).metal(), 4);
    let diamond = material(3, &item("SR2 Diamond"), [0; 4]);
    assert_eq!(diamond.count, 0);
    assert!(diamond.metals.is_empty());
}

#[test]
fn local_wardrobe_catalogue() {
    if std::env::var_os("SKATE2_STILWATER").is_none() {
        return;
    }
    let p = pack().expect("conversion");
    assert_eq!((p.hair.len(), p.beard.len(), p.hat.len()), (42, 43, 42));
    if p.wear.len() < 20 {
        return;
    } // Prior revisions have no belt library.
    assert_eq!(p.wear[19].len(), 14);
    if !p.hands.is_empty() {
        assert_eq!(p.hands.len(), 8);
        for (digits, body) in p.hands.iter().zip(&p.clips[4..]) {
            assert_eq!(digits.len(), body.len());
            for v in digits.iter().flatten() {
                assert!((v.iter().map(|x| x*x).sum::<f32>() - 1.).abs() < 0.001);
            }
            assert!(digits.windows(2).any(|pair| pair[0] != pair[1]));
        }
    }
    for (site, group) in p.wear.iter().enumerate() {
        assert!(!group.is_empty());
        for mesh in group {
            let mut names = (0..=2).filter_map(|source| wear_label(site, source, mesh));
            let label = names.next().expect("every item needs a source menu");
            assert!(!label.is_empty() && !label.starts_with("SR1 ") && !label.starts_with("SR2 "));
            assert!(names.next().is_none(), "duplicate source for {label}");
            let m = material(site, mesh, [255; 4]);
            assert!(m.count <= 3);
            assert!(m.colors.iter().all(|&c| usize::from(c) < COLORS.len()));
            assert!(m.metals.is_empty() || m.finish < m.metals.len());
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.vertices.len())
            );
        }
    }
}
