//# icu_provider = "2"
//# yoke = { version = "0.8", features = ["derive"] }
//# zerofrom = { version = "0.1", features = ["derive"] }
//# icu_locale_core = { version = "2", features = ["alloc"] }
use icu_provider::prelude::*;
use std::borrow::Cow;
icu_provider::data_marker!(HelloV1, Hello<'static>);
#[derive(Debug, PartialEq, Clone, yoke::Yokeable, zerofrom::ZeroFrom)]
pub struct Hello<'a> { message: Cow<'a, str> }
struct P;
impl DataProvider<HelloV1> for P {
    fn load(&self, req: DataRequest) -> Result<DataResponse<HelloV1>, DataError> {
        if req.id.locale.is_unknown() {
            return Err(DataErrorKind::IdentifierNotFound.into_error());
        }
        Ok(DataResponse { metadata: Default::default(), payload: DataPayload::from_owned(Hello { message: format!("hi {}", req.id.locale).into() }) })
    }
}
fn main() {
    let l: DataLocale = "de-AT".parse::<icu_locale_core::Locale>().unwrap().into();
    let r = P.load(DataRequest { id: DataIdentifierBorrowed::for_locale(&l), metadata: Default::default() }).unwrap();
    println!("{:?}", r.payload.get());
    println!("{}", P.load(Default::default()).err().unwrap());
}
