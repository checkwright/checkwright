//! spec: gone-inner-line.md §Whatever
/*! spec: gone-inner-block.md §Whatever */

/// spec: gone-outer-line.md §Whatever
pub fn outer() {}

/** spec: gone-outer-block.md §Whatever */
pub fn outer_block() {}

/* spec: gone-plain-block.md §Whatever */
pub fn plain_block() {}

/*
 * spec: SPEC-widget.md §Gone */
pub fn starred() {}

/** spec: SPEC-widget.md §Gone twice **/
pub fn closed_on_two_stars() {}

/*
 * spec: SPEC-widget.md §Gone thrice ***/
pub fn starred_closed_on_three_stars() {}
