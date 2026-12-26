pub static ROWS: &[Row] = &[
    Row::scalar("KIT_KEPT_KNOB", "", "KIT_KEPT_KNOB — a row"),
    Row::sensor_scalar(
        "KIT_NEW_KNOB",
        "",
        "KIT_NEW_KNOB — a row",
    ),
];

#[cfg(test)]
mod tests {
    const FIXTURE: Row = Row::scalar("KIT_TEST_ONLY", "", "outside the tables");
}
