//! The owned forms: [CommonErrorOwned] and [DetailOwned], what a host keeps.

use crate::raw::{RawCommonError, RawCommonErrorOwned, RawDetailOwned};
use crate::{
    CommonError, CommonErrorOwned, Detail, DetailOwned, impl_display, map_details, name_of,
    with_detail,
};
use core::fmt;
use shrink_wrap::prelude::*;

impl<D> DetailOwned<D> {
    /// A [Text](DetailOwned::Text) detail: `text` cut at a char boundary to [DETAIL_TEXT_BYTES_MAX](crate::DETAIL_TEXT_BYTES_MAX) bytes.
    pub fn text(text: &str) -> Self {
        let Detail::Text(text) = Detail::<()>::text(text) else {
            unreachable!("Detail::text builds a Text")
        };
        DetailOwned::Text(MaxLen::new_unchecked((*text).to_owned()))
    }

    /// Whether this is the empty text.
    pub fn is_empty(&self) -> bool {
        matches!(self, DetailOwned::Text(text) if text.is_empty())
    }

    /// The text, `None` for a typed detail.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            DetailOwned::Text(text) => Some(text),
            DetailOwned::Typed(_) => None,
        }
    }

    /// The typed value converted by `f`, the text kept.
    pub fn map<E>(self, f: impl FnOnce(D) -> E) -> DetailOwned<E> {
        match self {
            DetailOwned::Text(text) => DetailOwned::Text(text),
            DetailOwned::Typed(d) => DetailOwned::Typed(f(d)),
        }
    }

    /// [map](Self::map) with a conversion that can fail.
    pub fn try_map<E, Err>(
        self,
        f: impl FnOnce(D) -> Result<E, Err>,
    ) -> Result<DetailOwned<E>, Err> {
        Ok(match self {
            DetailOwned::Text(text) => DetailOwned::Text(text),
            DetailOwned::Typed(d) => DetailOwned::Typed(f(d)?),
        })
    }
}

impl<D: fmt::Display> fmt::Display for DetailOwned<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DetailOwned::Text(text) => f.write_str(text),
            DetailOwned::Typed(d) => d.fmt(f),
        }
    }
}

impl<D> CommonErrorOwned<D> {
    /// The variant's name, as in [CommonError::DOCS]; `Unknown` for a variant of a newer version.
    pub fn name(&self) -> &'static str {
        name_of(self.discriminant())
    }

    /// The same error with each typed detail converted by `f`.
    pub fn map_detail<E>(self, mut f: impl FnMut(D) -> E) -> CommonErrorOwned<E> {
        map_details!(self, CommonErrorOwned, |d| d.map(&mut f))
    }

    /// [map_detail](Self::map_detail) with a conversion that can fail.
    pub fn try_map_detail<E, Err>(
        self,
        mut f: impl FnMut(D) -> Result<E, Err>,
    ) -> Result<CommonErrorOwned<E>, Err> {
        Ok(map_details!(self, CommonErrorOwned, |d| d.try_map(&mut f)?))
    }

    /// The variant's detail, `None` for a variant without one.
    pub fn detail(&self) -> Option<&DetailOwned<D>> {
        match self {
            CommonErrorOwned::InvalidArgument { reason: d, .. }
            | CommonErrorOwned::InUse { by: d }
            | CommonErrorOwned::WrongState { reason: d }
            | CommonErrorOwned::NoPower { rail: d }
            | CommonErrorOwned::Refused { reason: d } => Some(d),
            _ => None,
        }
    }
}

impl<D> CommonErrorOwned<D> {
    /// The borrowed form, its texts borrowed and each typed detail converted by `f`.
    pub fn as_borrowed_with<'a, E>(&'a self, mut f: impl FnMut(&'a D) -> E) -> CommonError<'a, E> {
        let mut borrowed = |d: &'a DetailOwned<D>| match d {
            DetailOwned::Text(text) => Detail::Text(MaxLen::new_unchecked(text.as_str())),
            DetailOwned::Typed(value) => Detail::Typed(f(value)),
        };
        match self {
            CommonErrorOwned::Unsupported => CommonError::Unsupported,
            CommonErrorOwned::InvalidArgument { arg, reason } => CommonError::InvalidArgument {
                arg: *arg,
                reason: borrowed(reason),
            },
            CommonErrorOwned::InUse { by } => CommonError::InUse { by: borrowed(by) },
            CommonErrorOwned::Busy => CommonError::Busy,
            CommonErrorOwned::WrongState { reason } => CommonError::WrongState {
                reason: borrowed(reason),
            },
            CommonErrorOwned::NoPower { rail } => CommonError::NoPower {
                rail: borrowed(rail),
            },
            CommonErrorOwned::Refused { reason } => CommonError::Refused {
                reason: borrowed(reason),
            },
            CommonErrorOwned::Timeout => CommonError::Timeout,
            CommonErrorOwned::Fault { code } => CommonError::Fault { code: *code },
            CommonErrorOwned::Unknown(n) => CommonError::Unknown(*n),
        }
    }
}

impl<D: SerializeShrinkWrapOwned> CommonErrorOwned<D> {
    /// The protocol's form: each typed detail as its bytes.
    ///
    /// # Errors
    ///
    /// A typed detail failed to serialize.
    pub fn to_raw(&self) -> Result<RawCommonErrorOwned, shrink_wrap::Error> {
        self.as_borrowed_with(|d| d)
            .try_make_owned_with(|d| RawDetailOwned::encode(*d))
    }
}

impl RawCommonErrorOwned {
    /// The borrowed form, for writing it on: what a host server or a forwarder answers with.
    pub fn as_raw(&self) -> RawCommonError<'_> {
        self.as_borrowed_with(RawDetailOwned::as_raw)
    }

    /// The error with its typed detail decoded as the device's detail type `D`.
    ///
    /// # Errors
    ///
    /// The bytes of the detail are not a `D` of any version this one reads.
    pub fn typed<D: DeserializeShrinkWrapOwned>(
        &self,
    ) -> Result<CommonErrorOwned<D>, shrink_wrap::Error> {
        self.as_borrowed_with(|d| d)
            .try_make_owned_with(|raw| raw.decode())
    }
}

impl<D> CommonError<'_, D> {
    /// The same error owning its strings, each typed detail converted by `f`.
    ///
    /// # Errors
    ///
    /// The first error of `f`.
    pub fn try_make_owned_with<E, Err>(
        &self,
        mut f: impl FnMut(&D) -> Result<E, Err>,
    ) -> Result<CommonErrorOwned<E>, Err> {
        let mut owned = |d: &Detail<'_, D>| -> Result<DetailOwned<E>, Err> {
            Ok(match d {
                Detail::Text(text) => DetailOwned::Text(MaxLen::new_unchecked((**text).to_owned())),
                Detail::Typed(value) => DetailOwned::Typed(f(value)?),
            })
        };
        Ok(match self {
            CommonError::Unsupported => CommonErrorOwned::Unsupported,
            CommonError::InvalidArgument { arg, reason } => CommonErrorOwned::InvalidArgument {
                arg: *arg,
                reason: owned(reason)?,
            },
            CommonError::InUse { by } => CommonErrorOwned::InUse { by: owned(by)? },
            CommonError::Busy => CommonErrorOwned::Busy,
            CommonError::WrongState { reason } => CommonErrorOwned::WrongState {
                reason: owned(reason)?,
            },
            CommonError::NoPower { rail } => CommonErrorOwned::NoPower { rail: owned(rail)? },
            CommonError::Refused { reason } => CommonErrorOwned::Refused {
                reason: owned(reason)?,
            },
            CommonError::Timeout => CommonErrorOwned::Timeout,
            CommonError::Fault { code } => CommonErrorOwned::Fault { code: *code },
            CommonError::Unknown(n) => CommonErrorOwned::Unknown(*n),
        })
    }
}

impl<D: Clone> CommonError<'_, D> {
    /// The same error owning its strings.
    pub fn make_owned(&self) -> CommonErrorOwned<D> {
        let owned: Result<_, core::convert::Infallible> =
            self.try_make_owned_with(|d| Ok(d.clone()));
        match owned {
            Ok(owned) => owned,
            Err(never) => match never {},
        }
    }
}

impl_display!(CommonErrorOwned<D>);
