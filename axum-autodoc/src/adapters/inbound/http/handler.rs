use super::context::DocContext;
use super::input::DocInput;
use super::output::DocOutput;
use std::future::Future;

pub trait DocHandler<Args> {
    fn describe(cx: &mut DocContext<'_>);
}

macro_rules! impl_doc_handler {
    ($($arg:ident),*) => {
        impl<F, Fut, R, $($arg,)*> DocHandler<($($arg,)*)> for F
        where
            F: Fn($($arg),*) -> Fut,
            Fut: Future<Output = R>,
            R: DocOutput,
            $($arg: DocInput,)*
        {
            fn describe(cx: &mut DocContext<'_>) {
                $($arg::describe(cx);)*
                R::describe(cx);
            }
        }
    };
}

impl_doc_handler!();
impl_doc_handler!(A1);
impl_doc_handler!(A1, A2);
impl_doc_handler!(A1, A2, A3);
impl_doc_handler!(A1, A2, A3, A4);
impl_doc_handler!(A1, A2, A3, A4, A5);
impl_doc_handler!(A1, A2, A3, A4, A5, A6);
impl_doc_handler!(A1, A2, A3, A4, A5, A6, A7);
impl_doc_handler!(A1, A2, A3, A4, A5, A6, A7, A8);
impl_doc_handler!(A1, A2, A3, A4, A5, A6, A7, A8, A9);
impl_doc_handler!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10);
impl_doc_handler!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11);
impl_doc_handler!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12);
impl_doc_handler!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13);
impl_doc_handler!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14);
impl_doc_handler!(
    A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15
);
impl_doc_handler!(
    A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16
);
