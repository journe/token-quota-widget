pub fn resolve_target_index(centers: &[f32], from_index: usize, pointer_y: f32) -> usize {
    if centers.is_empty() {
        return 0;
    }
    centers
        .iter()
        .enumerate()
        .filter(|(index, center)| *index != from_index && **center < pointer_y)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_index_counts_centers_above_pointer() {
        let centers = [100.0, 200.0, 300.0, 400.0];
        assert_eq!(resolve_target_index(&centers, 0, 50.0), 0);
        assert_eq!(resolve_target_index(&centers, 0, 350.0), 2);
        assert_eq!(resolve_target_index(&centers, 2, 500.0), 3);
        assert_eq!(resolve_target_index(&centers, 3, 50.0), 0);
    }

    #[test]
    fn keeps_position_when_pointer_is_inside_dragged_card() {
        let centers = [100.0, 200.0, 300.0];
        assert_eq!(resolve_target_index(&centers, 1, 205.0), 1);
        assert_eq!(resolve_target_index(&centers, 1, 150.0), 1);
        assert_eq!(resolve_target_index(&centers, 1, 50.0), 0);
    }

    #[test]
    fn empty_bounds_resolve_to_zero() {
        assert_eq!(resolve_target_index(&[], 0, 100.0), 0);
    }
}
