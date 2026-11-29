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
include!("generated.rs");
