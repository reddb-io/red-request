//! A component's size as its Spec's own `Size`, whose names every generated module repeats.

/// A [`super::FieldSize`] in the Spec module `$spec`.
macro_rules! field_step {
    ($spec:ident, $size:expr) => {
        match $size {
            $crate::base::FieldSize::Xs => $spec::Size::Xs,
            $crate::base::FieldSize::Sm => $spec::Size::Sm,
            $crate::base::FieldSize::Md => $spec::Size::Md,
            $crate::base::FieldSize::Lg => $spec::Size::Lg,
            $crate::base::FieldSize::Xl => $spec::Size::Xl,
        }
    };
}

pub(crate) use field_step;
