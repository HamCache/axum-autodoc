use super::context::DocContext;
use super::input::DocInput;
use super::output::DocOutput;
use std::future::Future;

/// A handler whose arguments are all inputs and whose return type is an output: what a
/// documented route accepts.
///
/// It is implemented for every `async fn` of up to sixteen arguments that are [`DocInput`]s,
/// returning a [`DocOutput`](crate::DocOutput). You never implement it; it shows in a compile
/// error when an argument or the return type cannot describe itself.
///
/// ```
/// use axum::Json;
/// use axum::extract::Path;
/// use axum_autodoc::DocHandler;
///
/// fn documented<H: DocHandler<Args>, Args>(_handler: H) {}
///
/// async fn find_user(Path(id): Path<u32>) -> Json<u32> {
///     Json(id)
/// }
///
/// documented(find_user);
/// ```
#[diagnostic::on_unimplemented(
    message = "this handler cannot be documented",
    label = "every argument and the return type of a documented handler must be documented",
    note = "one argument or the return type of this handler is not documented, and the compiler cannot say which; check each argument for `DocInput` and the return type for `DocOutput`",
    note = "document an argument by implementing `DocInput` for it, and a response by implementing `DocOutput` for it, wrapping it in `Documented`, or, with the `macros` feature, `#[api(response(.., body = ..))]`",
    note = "the troubleshooting page lists a fix for each case: https://axum-autodoc.hamcache.work/guide/troubleshooting"
)]
pub trait DocHandler<Args> {
    /// Describes the handler's inputs, then its output, into the operation.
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
