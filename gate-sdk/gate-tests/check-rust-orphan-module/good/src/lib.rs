pub mod child;
mod inl {
    pub mod inner;
}
#[path = "loaded/file.rs"]
mod loaded;
#[cfg(test)]
mod gated;
#[cfg_attr(unix, path = "unix_impl.rs")]
mod plat;
include!(/* generated */ "generated.rs");
#[path = /* decoded */ "\x65scaped.rs"]
mod esc;
#[path = "\u{75}nicode.rs"]
mod uni;
#[path = "elsewhere"]
mod carved {
    pub mod deep;
}
#[path = "naive.rs"]
mod naïve;
include!("trailing.rs",);
