use super::rejection::RequestRejection;
use super::validated::BodyRejection;
use super::{DocContext, DocInput};
use crate::adapters::outbound::validate;
#[cfg(not(autodoc_disabled))]
use crate::domain::Json;
use crate::domain::{MalformedRequest, PayloadTooLarge, UnsupportedMediaType};
use axum::body::Bytes;
use axum::extract::{FromRequest, Multipart, Request};
use axum::http::{StatusCode, header};
use garde::Validate;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Deserialize;
use serde::de::value::{MapDeserializer, SeqDeserializer, StringDeserializer};
use serde::de::{self, DeserializeOwned, Deserializer, IntoDeserializer, Visitor};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

type DeError = de::value::Error;

/// A validated extractor for a `multipart/form-data` body: reads the parts into `T`, runs
/// garde's validation, then calls the handler.
///
/// Text fields, numbers, booleans and lists are plain fields; a file is a [`File`], a `Vec<File>`
/// takes several under one name and an `Option<File>` makes one optional. Documented as a
/// required `multipart/form-data` body, and a request rejection for 400, 413 and 415.
///
/// ```
/// use axum_autodoc::{ApiRouter, File, Upload};
/// use garde::Validate;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct NewAvatar {
///     #[garde(length(min = 1))]
///     name: String,
///     #[garde(skip)]
///     image: File,
/// }
///
/// async fn upload(Upload(form): Upload<NewAvatar>) -> String {
///     format!("{}: {} bytes", form.name, form.image.bytes.len())
/// }
///
/// let app: axum::Router = ApiRouter::new().post("/avatars", upload).finish(());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Upload<T>(pub T);

/// A file part of an [`Upload`] form, documented as `{ "type": "string", "format": "binary" }`.
///
/// ```
/// use axum_autodoc::{ApiRouter, File, Upload};
/// use garde::Validate;
/// use schemars::JsonSchema;
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Validate, JsonSchema)]
/// struct Gallery {
///     #[garde(skip)]
///     cover: Option<File>,
///     #[garde(skip)]
///     photos: Vec<File>,
/// }
///
/// async fn publish(Upload(gallery): Upload<Gallery>) -> String {
///     let cover = gallery.cover.map_or(0, |cover| cover.bytes.len());
///     let names: Vec<_> = gallery
///         .photos
///         .iter()
///         .map(|photo| photo.file_name.as_deref().unwrap_or("unnamed"))
///         .collect();
///     format!("cover {cover} bytes, photos {names:?}")
/// }
///
/// let app: axum::Router = ApiRouter::new().post("/galleries", publish).finish(());
///
/// # #[cfg(not(autodoc_disabled))]
/// # {
/// let document = ApiRouter::<()>::new().post("/galleries", publish).document();
/// let document = serde_json::to_value(&document).unwrap();
/// let body = &document["paths"]["/galleries"]["post"]["requestBody"];
/// assert_eq!(body["required"], true);
///
/// let reference = body["content"]["multipart/form-data"]["schema"]["$ref"].as_str().unwrap();
/// let gallery = &document["components"]["schemas"][reference.rsplit('/').next().unwrap()];
/// assert_eq!(gallery["properties"]["photos"]["items"]["format"], "binary");
/// # }
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct File {
    /// The file name the client sent, if any.
    pub file_name: Option<String>,
    /// The part's content type, if the client sent one.
    pub content_type: Option<String>,
    /// The file's contents.
    pub bytes: Bytes,
}

impl JsonSchema for File {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("File")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "format": "binary",
            "contentMediaType": "application/octet-stream"
        })
    }
}

struct RawBytes(Vec<u8>);

impl<'de> Deserialize<'de> for RawBytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BytesVisitor;

        impl Visitor<'_> for BytesVisitor {
            type Value = RawBytes;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an uploaded file")
            }

            fn visit_bytes<E: de::Error>(self, v: &[u8]) -> Result<RawBytes, E> {
                Ok(RawBytes(v.to_vec()))
            }

            fn visit_byte_buf<E: de::Error>(self, v: Vec<u8>) -> Result<RawBytes, E> {
                Ok(RawBytes(v))
            }
        }

        deserializer.deserialize_byte_buf(BytesVisitor)
    }
}

#[derive(Deserialize)]
struct FileWire {
    file_name: Option<String>,
    content_type: Option<String>,
    bytes: RawBytes,
}

impl<'de> Deserialize<'de> for File {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = FileWire::deserialize(deserializer)?;
        Ok(Self {
            file_name: wire.file_name,
            content_type: wire.content_type,
            bytes: Bytes::from(wire.bytes.0),
        })
    }
}

enum FileEntry {
    Name(Option<String>),
    Type(Option<String>),
    Bytes(Bytes),
}

impl IntoDeserializer<'_, DeError> for FileEntry {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for FileEntry {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self {
            Self::Name(Some(s)) | Self::Type(Some(s)) => visitor.visit_string(s),
            Self::Name(None) | Self::Type(None) => visitor.visit_none(),
            Self::Bytes(b) => visitor.visit_byte_buf(Vec::from(b)),
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self {
            Self::Name(Some(s)) | Self::Type(Some(s)) => {
                visitor.visit_some(StringDeserializer::<DeError>::new(s))
            }
            Self::Name(None) | Self::Type(None) => visitor.visit_none(),
            Self::Bytes(b) => visitor.visit_byte_buf(Vec::from(b)),
        }
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple tuple_struct
        map struct enum identifier ignored_any
    }
}

#[derive(Debug)]
enum Part {
    Text(String),
    File(File),
}

struct PartDe(Part);

impl IntoDeserializer<'_, DeError> for PartDe {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

fn file_map<'de, V: Visitor<'de>>(file: File, visitor: V) -> Result<V::Value, DeError> {
    let entries = vec![
        ("file_name", FileEntry::Name(file.file_name)),
        ("content_type", FileEntry::Type(file.content_type)),
        ("bytes", FileEntry::Bytes(file.bytes)),
    ];
    visitor.visit_map(MapDeserializer::new(entries.into_iter()))
}

fn parse_bool(text: &str) -> Result<bool, DeError> {
    match text.trim().to_ascii_lowercase().as_str() {
        "true" | "on" | "1" => Ok(true),
        "false" | "off" | "0" => Ok(false),
        other => Err(de::Error::custom(format!("invalid boolean `{other}`"))),
    }
}

macro_rules! part_parse {
    ($($method:ident => $visit:ident: $ty:ty),* $(,)?) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
                match self.0 {
                    Part::Text(text) => match text.trim().parse::<$ty>() {
                        Ok(n) => visitor.$visit(n),
                        Err(e) => Err(de::Error::custom(format!("invalid value `{text}`: {e}"))),
                    },
                    file @ Part::File(_) => Self(file).deserialize_any(visitor),
                }
            }
        )*
    };
}

impl<'de> Deserializer<'de> for PartDe {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0 {
            Part::Text(text) => visitor.visit_string(text),
            Part::File(file) => file_map(file, visitor),
        }
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0 {
            Part::Text(text) => visitor.visit_bool(parse_bool(&text)?),
            file @ Part::File(_) => Self(file).deserialize_any(visitor),
        }
    }

    part_parse! {
        deserialize_i8 => visit_i8: i8,
        deserialize_i16 => visit_i16: i16,
        deserialize_i32 => visit_i32: i32,
        deserialize_i64 => visit_i64: i64,
        deserialize_i128 => visit_i128: i128,
        deserialize_u8 => visit_u8: u8,
        deserialize_u16 => visit_u16: u16,
        deserialize_u32 => visit_u32: u32,
        deserialize_u64 => visit_u64: u64,
        deserialize_u128 => visit_u128: u128,
        deserialize_f32 => visit_f32: f32,
        deserialize_f64 => visit_f64: f64,
        deserialize_char => visit_char: char,
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match &self.0 {
            Part::Text(text) if text.is_empty() => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, DeError> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, DeError> {
        match self.0 {
            Part::Text(text) => visitor.visit_enum(text.into_deserializer()),
            file @ Part::File(_) => Self(file).deserialize_any(visitor),
        }
    }

    serde::forward_to_deserialize_any! {
        str string bytes byte_buf unit unit_struct seq tuple tuple_struct map
        struct identifier ignored_any
    }
}

struct Field(Vec<Part>);

impl IntoDeserializer<'_, DeError> for Field {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl Field {
    fn single(mut self) -> Result<PartDe, Self> {
        if self.0.len() == 1
            && let Some(part) = self.0.pop()
        {
            return Ok(PartDe(part));
        }
        Err(self)
    }
}

macro_rules! field_delegate {
    ($($method:ident),* $(,)?) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
                match self.single() {
                    Ok(part) => part.$method(visitor),
                    Err(field) => field.deserialize_any(visitor),
                }
            }
        )*
    };
}

impl<'de> Deserializer<'de> for Field {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.single() {
            Ok(part) => part.deserialize_any(visitor),
            Err(field) => visitor.visit_seq(SeqDeserializer::new(field.0.into_iter().map(PartDe))),
        }
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        visitor.visit_seq(SeqDeserializer::new(self.0.into_iter().map(PartDe)))
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, DeError> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, DeError> {
        self.deserialize_seq(visitor)
    }

    field_delegate! {
        deserialize_bool, deserialize_i8, deserialize_i16, deserialize_i32,
        deserialize_i64, deserialize_i128, deserialize_u8, deserialize_u16,
        deserialize_u32, deserialize_u64, deserialize_u128, deserialize_f32,
        deserialize_f64, deserialize_char,
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0.as_slice() {
            [Part::Text(text)] if text.is_empty() => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, DeError> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, DeError> {
        match self.single() {
            Ok(part) => part.deserialize_enum(name, variants, visitor),
            Err(field) => field.deserialize_any(visitor),
        }
    }

    serde::forward_to_deserialize_any! {
        str string bytes byte_buf unit unit_struct map struct identifier ignored_any
    }
}

fn is_blank_file(file: &File) -> bool {
    file.file_name.as_deref().is_none_or(str::is_empty) && file.bytes.is_empty()
}

fn rejection_of(error: &axum::extract::multipart::MultipartError) -> BodyRejection {
    if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        PayloadTooLarge(error.body_text()).into()
    } else {
        MalformedRequest(error.body_text()).into()
    }
}

async fn collect(mut multipart: Multipart) -> Result<BTreeMap<String, Vec<Part>>, BodyRejection> {
    let mut fields: BTreeMap<String, Vec<Part>> = BTreeMap::new();
    while let Some(field) = multipart.next_field().await.map_err(|e| rejection_of(&e))? {
        let Some(name) = field.name().map(str::to_owned) else {
            return Err(MalformedRequest("multipart field without a name".to_string()).into());
        };
        let file_name = field.file_name().map(str::to_owned);
        let content_type = field.content_type().map(ToString::to_string);
        let part = if file_name.is_some() {
            let bytes = field.bytes().await.map_err(|e| rejection_of(&e))?;
            let file = File {
                file_name,
                content_type,
                bytes,
            };
            if is_blank_file(&file) {
                continue;
            }
            Part::File(file)
        } else {
            Part::Text(field.text().await.map_err(|e| rejection_of(&e))?)
        };
        fields.entry(name).or_default().push(part);
    }
    Ok(fields)
}

fn is_multipart(req: &Request) -> bool {
    req.headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            const PREFIX: &[u8] = b"multipart/form-data";
            v.trim_start()
                .as_bytes()
                .get(..PREFIX.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(PREFIX))
        })
}

impl<S, T> FromRequest<S> for Upload<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
    T::Context: Default,
{
    type Rejection = BodyRejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        if !is_multipart(&req) {
            return Err(UnsupportedMediaType("multipart/form-data".to_string()).into());
        }
        let multipart = Multipart::from_request(req, state)
            .await
            .map_err(|e| MalformedRequest(e.body_text()))?;
        let fields = collect(multipart).await?;
        let value = T::deserialize(MapDeserializer::new(
            fields.into_iter().map(|(name, parts)| (name, Field(parts))),
        ))
        .map_err(|e: DeError| {
            MalformedRequest(format!("Failed to deserialize multipart form: {e}"))
        })?;
        Ok(Self(validate(value)?))
    }
}

impl<T: JsonSchema> DocInput for Upload<T> {
    fn describe(cx: &mut DocContext<'_>) {
        cx.body::<T>("multipart/form-data");
        RequestRejection::document(cx, 400);
        RequestRejection::document(cx, 413);
        RequestRejection::document(cx, 415);
    }
}

#[cfg(not(autodoc_disabled))]
impl DocInput for Multipart {
    fn describe(cx: &mut DocContext<'_>) {
        cx.raw_body(
            "multipart/form-data",
            Json::object([("type", Json::string("object"))]),
        );
    }
}

#[cfg(autodoc_disabled)]
impl DocInput for Multipart {}
