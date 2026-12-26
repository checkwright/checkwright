pub static ROWS: &[Row] = &[
    Row::scalar("KIT_KEPT_KNOB", "", "KIT_KEPT_KNOB — a row"),
    Row::scalar(
        "KIT_OLD_KNOB",
        "",
        "KIT_OLD_KNOB — a row",
    ),
];

#[cfg(test)]
mod tests {
    const FIXTURE: Row = Row::scalar("KIT_TEST_ONLY", "", "outside the tables");
}
